@echo off
setlocal
set "NOVA_PROFILE="
set "NOVA_BENCH=1"
echo XeSS timing capture is on. GPU profiling is off.
echo After exiting the game look in logs for nova-bench-*.csv
call "%~dp0launcher.cmd"
endlocal
