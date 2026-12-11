# The tcslog-tools package's checks, which tcs-helpers' make-check.sh puts
# into its installation check, /opt/tcs/libexec/check/tcslog-tools: see
# check.sh.in there for the functions they call and $files.

# A log of three segment files, one record of "#N 1234567" in each, as
# tcslog-gen 0.7.0 wrote it with -n 3, and a file that is no segment.
mkdir "$files/logs"
{
	printf '\164\143\163\154\157\147\163\146\060\061\061\060\311\162\341\201'
	printf '\165\120\360\030\311\162\341\201\165\120\360\030\105\000\000\000'
	printf '\000\000\000\000\000\000\000\000\001\000\000\000\000\000\000\000'
	printf '\000\000\000\000\000\012\000\000\000\043\061\040\061\062\063\064'
	printf '\065\066\067\012\000'
} > "$files/logs/log18f0-5075-81e1-72c9.seg"
{
	printf '\164\143\163\154\157\147\163\146\060\061\061\060\025\011\342\201'
	printf '\165\120\360\030\311\162\341\201\165\120\360\030\105\000\000\000'
	printf '\014\000\000\000\000\000\000\000\001\000\000\000\000\001\000\000'
	printf '\000\000\000\000\000\000\000\043\062\040\061\062\063\064\065\066'
	printf '\067\012\000\000\000'
} > "$files/logs/log18f0-5075-81e2-0915.seg"
{
	printf '\164\143\163\154\157\147\163\146\060\061\061\060\363\072\342\201'
	printf '\165\120\360\030\311\162\341\201\165\120\360\030\105\000\000\000'
	printf '\012\000\000\000\000\000\000\000\001\000\000\000\000\002\000\000'
	printf '\000\000\000\000\000\043\063\040\061\062\063\064\065\066\067'
} > "$files/logs/log18f0-5075-81e2-3af3.seg"
printf 'junk' > "$files/junk.seg"

# The log reader: the three records, in order, as text, and its version.
check_tcslog_dump() {
	check_output tcslog-dump "--version" "tcslog-dump " --version
	check_output tcslog-dump "reads a log of three files" \
		"#3 1234567 (10 bytes)" -t "$files/logs" log .seg
}

# The header reader: a segment file's header, and its refusal of a file
# that is not one.
check_tcslog_dumphdr() {
	check_output tcslog-dumphdr "reads a segment header" \
		"format=VariableSimple, sequence=0" \
		"$files/logs/log18f0-5075-81e1-72c9.seg"
	check_refusal tcslog-dumphdr "refuses a file that is no segment" \
		"junk.seg" "$files/junk.seg"
}
