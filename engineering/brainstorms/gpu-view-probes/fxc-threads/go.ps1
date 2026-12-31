param([string]$c,[string]$mode,[int]$n,[int]$runs,[int]$s)
$dead=0; $codes=@{}; $total=0
for($i=0;$i -lt $runs;$i++){ $o = .\fxc-probe.exe $c $mode $n $s 2>$null; $x=$LASTEXITCODE; if($x -ne 0){$dead++; $codes[('0x{0:X8}' -f $x)]++}; if("$o" -match 'pipelines=(\d+)'){$total+=[int64]$matches[1]} }
"$mode threads=$n runs=$runs x ${s}s crashed=$dead codes=$(($codes.GetEnumerator() | % { "$($_.Key) x$($_.Value)" }) -join ', ') pipelines_in_survivors=$total"
