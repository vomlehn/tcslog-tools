all:	index.html tcslog-tools.html

# The page the site gives at docs/: what each document here is, made from
# README.rst, which GitHub shows when the directory is browsed.
index.html: README.rst
	rst2html README.rst index.html

tcslog-tools.html: tcslog-tools.rst
	rst2html tcslog-tools.rst tcslog-tools.html

.PHONY: clean
clean:
	rm -f index.html tcslog-tools.html

.PHONY: distclean
distclean: clean
