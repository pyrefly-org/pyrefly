/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

use crate::testcase;

testcase!(
    test_str_to_str,
    r#"
def f(x: str) -> None:
    y = str(x)  # E: Unnecessary `str()` call; argument is already of type `str`
"#,
);

testcase!(
    test_int_to_int,
    r#"
def f(x: int) -> None:
    y = int(x)  # E: Unnecessary `int()` call; argument is already of type `int`
"#,
);

testcase!(
    test_float_to_float_ok,
    r#"
def f(x: float) -> None:
    y = float(x)  # OK - `x` may be an int due to numeric tower compatibility.
"#,
);

testcase!(
    test_int_to_str_ok,
    r#"
def f(x: int) -> None:
    y = str(x)  # OK - converting int to str
"#,
);

testcase!(
    test_bool_to_int_ok,
    r#"
def f(x: bool) -> None:
    y = int(x)  # OK - bool is a subtype of int, types are not equal
"#,
);

testcase!(
    test_any_ok,
    r#"
from typing import Any
def f(x: Any) -> None:
    y = str(x)  # OK - argument is Any, type is unknown
"#,
);

testcase!(
    test_bytes_to_bytes,
    r#"
def f(x: bytes) -> None:
    y = bytes(x)  # E: Unnecessary `bytes()` call; argument is already of type `bytes`
"#,
);

testcase!(
    test_bool_to_bool,
    r#"
def f(x: bool) -> None:
    y = bool(x)  # E: Unnecessary `bool()` call; argument is already of type `bool`
"#,
);

testcase!(
    test_bool_to_bool_in_conditional,
    r#"
def f(x: bool) -> None:
    if bool(x):  # E: Unnecessary `bool()` call; argument is already of type `bool`
        pass
"#,
);

testcase!(
    test_literal_bool_ok,
    r#"
from typing import Literal
def f(x: Literal[True]) -> None:
    y = bool(x)  # OK - Literal[True] is not exactly bool
"#,
);

testcase!(
    test_no_args_ok,
    r#"
def f() -> None:
    y = str()  # OK - no argument
"#,
);

testcase!(
    test_new_type_to_same_new_type,
    r#"
from typing import NewType
UserId = NewType("UserId", int)
def f(x: UserId) -> None:
    y = UserId(x)  # E: Unnecessary `UserId()` call; argument is already of type `UserId`
"#,
);

testcase!(
    test_new_type_from_base_ok,
    r#"
from typing import NewType
UserId = NewType("UserId", int)
def f(x: int) -> None:
    y = UserId(x)  # OK - converting int to UserId
    z = UserId(3)  # OK - converting a literal int to UserId
"#,
);

testcase!(
    test_new_type_from_other_new_type_ok,
    r#"
from typing import NewType
UserId = NewType("UserId", int)
AdminId = NewType("AdminId", UserId)
def f(user: UserId, admin: AdminId) -> None:
    a = AdminId(user)  # OK - converting UserId to AdminId
    b = UserId(admin)  # OK - AdminId is a subtype of UserId, types are not equal
    c = AdminId(admin)  # E: Unnecessary `AdminId()` call; argument is already of type `AdminId`
"#,
);

testcase!(
    test_new_type_any_ok,
    r#"
from typing import Any, NewType
UserId = NewType("UserId", int)
def f(x: Any) -> None:
    y = UserId(x)  # OK - argument is Any, type is unknown
"#,
);

testcase!(
    test_new_type_of_generic_base,
    r#"
from typing import NewType
Ids = NewType("Ids", list[int])
def f(x: Ids, y: list[int]) -> None:
    a = Ids(x)  # E: Unnecessary `Ids()` call; argument is already of type `Ids`
    b = Ids(y)  # OK - converting list[int] to Ids
"#,
);

testcase!(
    test_new_type_attribute_access,
    r#"
import typing
UserId = typing.NewType("UserId", int)
class User:
    id: UserId
def f(user: User) -> None:
    y = UserId(user.id)  # E: Unnecessary `UserId()` call; argument is already of type `UserId`
"#,
);
