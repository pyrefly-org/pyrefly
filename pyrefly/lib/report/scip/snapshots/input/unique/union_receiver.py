# Copyright (c) Meta Platforms, Inc. and affiliates.
#
# This source code is licensed under the MIT license found in the
# LICENSE file in the root directory of this source tree.


class A:
    def method(self) -> int:
        return 1


class B:
    def method(self) -> int:
        return 2


def on_union(x: A | B) -> int:
    return x.method()


def on_union_reversed(x: B | A) -> int:
    return x.method()
