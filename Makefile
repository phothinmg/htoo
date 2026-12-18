SHELL := bash

.PHONY: gpg test install-hooks commit

gpg:
	bash scripts/gpg.sh 

test:
	cargo test

install-hooks:
	bash scripts/install-hooks.sh 
commit:
	bash scripts/commit.sh
