local M={}
function M.collect()
local checks=require("checks")
local nixio=require("nixio")

local pipe=assert(io.popen([==[ruby -ryaml - 2>/dev/null <<'RUBY'
begin
  STDOUT.binmode
  raw = File.binread(ENV.fetch("PULSE_PROFILE"), 4194305)
  abort if raw.bytesize > 4194304
  cfg = YAML.safe_load(raw.force_encoding("UTF-8"), aliases: true)
  # Cron on embedded systems often supplies a C locale. Compare UTF-8 bytes.
  group_name = ENV.fetch("PULSE_GROUP").dup.force_encoding("UTF-8")
  group = cfg.fetch("proxy-groups").find { |g| g["name"] == group_name }
  wanted = group.fetch("proxies")
  abort unless wanted.is_a?(Array)
  seen = {}
  cfg.fetch("proxies").each do |node|
    name, host, port = node.values_at("name", "server", "port")
    next unless name.is_a?(String) && wanted.include?(name)
    next unless name.bytesize.between?(1,256) && name !~ /[[:cntrl:]]/
    next unless host.is_a?(String) && host.bytesize <= 253 && host.match?(/\A[a-zA-Z0-9._-]+\z/)
    next unless port.to_s.match?(/\A[0-9]{1,5}\z/) && port.to_i.between?(1,65535)
    abort if seen[name] || seen.length >= 64
    seen[name] = true
    puts [host,port,name].join("\t")
  end
  puts "END"
rescue StandardError
  exit 1
end
RUBY
]==],"r"))
-- Consume the complete stream before doing DNS. Never publish partial parser output.
local rows,done={},false
for line in pipe:lines() do
  if line=="END" then done=true;break end
  local host,port,name=line:match("^([%w%.%_%-]+)\t(%d+)\t([^%c]+)$")
  port=tonumber(port)
  if not host or #host>253 or #name>256 or port<1 or port>65535 or #rows>=64 then break end
  rows[#rows+1]={host,port,name}
end
pipe:close()
assert(done,"Pulse profile import incomplete")

-- Keep hosts with several ports consistent within this refresh, including on DNS errors.
local resolved,result={},{}
for _,row in ipairs(rows) do
  local host,port,name=row[1],row[2],row[3]
  if resolved[host]==nil then
    resolved[host]=false
    if host:match("^[%d%.]+$") then
      if checks.public(host) then resolved[host]=host end
    else
      local ok,answers=pcall(nixio.getaddrinfo,host,"inet")
      if ok and type(answers)=="table" then
        for _,a in ipairs(answers) do
          if checks.public(a.address) then resolved[host]=a.address;break end
        end
      end
    end
  end
  if resolved[host] then result[name]={resolved[host],port} end
end
assert(next(result),"No usable Pulse targets")
return {targets=result,generated=os.time()}
end
return M
