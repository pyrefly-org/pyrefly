/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

use crate::django_testcase;
use crate::test::django::util::django_env;
use crate::test::django::util::django_env_with_infer_with_first_use;
use crate::test::util::TestEnv;
use crate::testcase;

fn django_model_utils_env() -> TestEnv {
    let mut env = django_env();
    env.add(
        "model_utils.managers",
        r#"
from typing import TypeVar

from django.db import models

ModelT = TypeVar("ModelT", bound=models.Model, covariant=True)

class InheritanceQuerySet(models.QuerySet[ModelT]): ...

class InheritanceManager(models.Manager[ModelT]):
    def select_subclasses(self) -> InheritanceQuerySet[ModelT]: ...
"#,
    );
    env
}

testcase!(
    test_django_model_utils_custom_manager,
    django_model_utils_env(),
    r#"
from typing import assert_type

from django.db import models
from model_utils.managers import InheritanceManager, InheritanceQuerySet

class Place(models.Model):
    objects = InheritanceManager()

assert_type(Place.objects, InheritanceManager[Place])
assert_type(Place.objects.select_subclasses(), InheritanceQuerySet[Place])
assert_type(Place.objects.get(), Place)
assert_type(Place.objects.create(), Place)
assert_type(Place.objects.filter(), models.QuerySet[Place])

class Child(Place):
    objects = models.Manager()

assert_type(Child.objects, models.Manager[Child])
assert_type(Child.objects.get(), Child)

class SiblingManager(models.Manager):
    def custom(self) -> int:
        return 1

class OtherChild(Place):
    objects = SiblingManager()

assert_type(OtherChild.objects, SiblingManager)
assert_type(OtherChild.objects.get(), OtherChild)
assert_type(OtherChild.objects.custom(), int)
"#,
);

django_testcase!(
    test_bare_custom_manager_model_binding,
    r#"
from typing import assert_type
from django.db import models

class PersonManager(models.Manager):
    def custom(self) -> int:
        return 1

class Person(models.Model):
    objects = PersonManager()

class Child(Person): ...

assert_type(Person.objects, PersonManager)
assert_type(Person.objects.get(), Person)
assert_type(Person.objects.create(), Person)
assert_type(Person.objects.filter(), models.QuerySet[Person])
assert_type(Person.objects.model, type[Person])
assert_type(Person.objects.custom(), int)
assert_type(Person.objects.db_manager().get(), Person)
assert_type(Child.objects.get(), Child)
assert_type(Child.objects.filter(), models.QuerySet[Child])

def accept_manager(manager: models.Manager[Person]) -> None: ...
accept_manager(Person.objects)
"#,
);

django_testcase!(
    test_custom_manager_constructor_arguments,
    r#"
from typing import Generic, TypeVar, assert_type
from django.db import models

T = TypeVar("T")
M = TypeVar("M", bound=models.Model)

class CustomManager(models.Manager[M], Generic[T, M]):
    def __init__(self, value: T) -> None:
        self.value = value

    def custom(self) -> T:
        return self.value

class Person(models.Model):
    objects = CustomManager("label")

assert_type(Person.objects, CustomManager[str, Person])
assert_type(Person.objects.custom(), str)
assert_type(Person.objects.get(), Person)

class Ordinary:
    objects = models.Manager[Person]()

assert_type(Ordinary.objects.get(), Person)
"#,
);

testcase!(
    test_manager_binding_without_first_use,
    django_env_with_infer_with_first_use(false).enable_partially_unknown_type_error(),
    r#"
from typing import Generic, TypeVar, assert_type
from django.db import models

M = TypeVar("M", bound=models.Model)
T = TypeVar("T")

class GenericManager(models.Manager[M]): ...
class ExtraManager(models.Manager[M], Generic[T, M]): ...
class BareManager(models.Manager): ...

class Plain(models.Model):
    objects = models.Manager()

class GenericModel(models.Model):
    objects = GenericManager()

class Bare(models.Model):
    objects = BareManager()

class Partial(models.Model):
    records = ExtraManager()  # E: This expression's type is partially unknown

class Other(models.Model): ...

class Complete(models.Model):
    records = ExtraManager[int, Other]()

assert_type(Plain.objects.get(), Plain)
assert_type(GenericModel.objects, GenericManager[GenericModel])
assert_type(Bare.objects.get(), Bare)
assert_type(Complete.records, ExtraManager[int, Complete])
"#,
);

testcase!(
    test_manager_binding_with_first_use,
    django_env().enable_partially_unknown_type_error(),
    r#"
from typing import TypeVar, assert_type
from django.db import models

M = TypeVar("M", bound=models.Model)
class CustomManager(models.Manager[M]): ...

class Person(models.Model):
    objects = models.Manager()
    records = CustomManager()

assert_type(Person.objects.get(), Person)
assert_type(Person.records, CustomManager[Person])
"#,
);

django_testcase!(
    test_manager_binding_constructor_boundaries,
    r#"
from typing import TypeVar, assert_type
from django.db import models

M = TypeVar("M", bound=models.Model)
class RequiredManager(models.Manager[M]):
    def __init__(self, value: int) -> None:
        self.value = value

class Person(models.Model):
    objects = RequiredManager("bad")  # E: not assignable to parameter `value` with type `int`
    records = RequiredManager()  # E: Missing argument `value`

assert_type(Person.objects.get(), Person)
assert_type(Person.records.get(), Person)

class Other(models.Model): ...
class DifferentManager(models.Manager):
    def __new__(cls) -> models.Manager[Other]:
        return models.Manager[Other]()

def factory() -> models.Manager[Other]:
    return models.Manager[Other]()

class Boundary(models.Model):
    factory_records = factory()
    different_records = DifferentManager()

assert_type(Boundary.factory_records.get(), Other)
assert_type(Boundary.different_records.get(), Other)
"#,
);

django_testcase!(
    test_model,
    r#"
from typing import assert_type

from django.db import models

class Person(models.Model):
    first_name = models.CharField(max_length=30)

p = Person(first_name="Alice")
assert_type(p.first_name, str)
"#,
);

django_testcase!(
    test_model_admin_tuple,
    r#"
from django.contrib import admin
from django.db import models

class Person(models.Model):
    first_name = models.CharField(max_length=None)
    last_name = models.CharField(max_length=None)
    birthday = models.DateField()

class PersonFieldsetTupleAdmin(admin.ModelAdmin[Person]):
    fieldsets = (
        (
            "Personal Details",
            {
                "description": "Personal details of a person.",
                "fields": (("first_name", "last_name"), "birthday"),
            },
        ),
    )
"#,
);

django_testcase!(
    test_model_admin_list,
    r#"
from django.contrib import admin 
from django.db import models

class Person(models.Model):
    first_name = models.CharField(max_length=None)
    last_name = models.CharField(max_length=None)
    birthday = models.DateField()

class PersonFieldsetListAdmin(admin.ModelAdmin[Person]):
    fieldsets = [
        (
            "Personal Details",
            {
                "description": "Personal details of a person.",
                "fields": [["first_name", "last_name"], "birthday"],
            },
        )
    ]
"#,
);

django_testcase!(
    test_meta_override_without_inheritance,
    r#"
from django.db import models

class DateTimeMixin(models.Model):

    created_at = models.DateTimeField(auto_now_add=True, editable=False)
    updated_at = models.DateTimeField(auto_now=True)

    class Meta:
        abstract = True

class Invoice(DateTimeMixin):
    class Meta:
        verbose_name = "Invoice"
        verbose_name_plural = "Invoices"
"#,
);

django_testcase!(
    test_manager_from_queryset,
    r#"
from typing import assert_type
from django.db import models

class BookQuerySet(models.QuerySet["Book"]):
    def published(self) -> "BookQuerySet":
        return self.filter(is_published=True)

class CustomManager(models.Manager["Book"]):
    def custom(self) -> int:
        return 1

BookManager = models.Manager.from_queryset(BookQuerySet)

class SubclassedManager(models.Manager.from_queryset(BookQuerySet)):
    def subclassed(self) -> int:
        return 1

class Book(models.Model):
    is_published = models.BooleanField(default=False)

    objects = BookManager()
    inline = models.Manager.from_queryset(BookQuerySet)()
    subclass = SubclassedManager()
    custom = CustomManager.from_queryset(BookQuerySet)()

assert_type(Book.objects.published(), BookQuerySet)
assert_type(Book.inline.published(), BookQuerySet)
assert_type(Book.subclass.published(), BookQuerySet)
assert_type(Book.custom.published(), BookQuerySet)
assert_type(Book.objects.all(), BookQuerySet)
assert_type(Book.objects.all().published().get(), Book)
assert_type(Book.objects.filter(is_published=True), BookQuerySet)
assert_type(Book.subclass.all(), BookQuerySet)
assert_type(Book.custom.all(), BookQuerySet)
assert_type(Book.subclass.subclassed(), int)
assert_type(Book.custom.custom(), int)
"#,
);

django_testcase!(
    test_manager_from_queryset_binding,
    r#"
from typing import Any, Self, assert_type
from django.db import models

class Q[T: models.Model](models.QuerySet[T]):
    def active(self) -> Self:
        return self

    def first_active(self) -> T:
        return self.get()

    def _private(self) -> int:
        return 1

    def shared(self) -> int:
        return 1

class OverridingManager(models.Manager.from_queryset(Q)):
    def shared(self) -> str:
        return ""

class GenericManager[T: models.Model](models.Manager[T]):
    def generic(self) -> T:
        return self.get()

class Base(models.Model):
    objects = models.Manager.from_queryset(Q)()
    generic = GenericManager.from_queryset(Q)()
    keyword = models.Manager.from_queryset(queryset_class=Q)()
    overriding = OverridingManager()

    class Meta:
        abstract = True

class Child(Base): ...

assert_type(Child.objects.first_active(), Child)
assert_type(Child.objects.active().first_active(), Child)
assert_type(Child.objects.all().first_active(), Child)
assert_type(Child.keyword.first_active(), Child)
assert_type(Child.generic.first_active(), Child)
assert_type(Child.generic.generic(), Child)
assert_type(Child.overriding.first_active(), Child)
assert_type(Child.overriding.shared(), str)
assert_type(Child.objects.shared(), int)
Child.objects._private()  # E: Object of class `Manager` has no attribute `_private`
Child.objects.delete()  # E: Object of class `Manager` has no attribute `delete`

def dynamic(queryset_class: type[models.QuerySet[Any]]) -> None:
    manager = models.Manager.from_queryset(queryset_class)()
    assert_type(manager.count(), int)

standalone = models.Manager.from_queryset(Q)()
assert_type(standalone.active(), Q[Any])
assert_type(standalone.first_active(), Any)
"#,
);

django_testcase!(
    test_manager_from_queryset_twice,
    r#"
from typing import assert_type
from django.db import models

class BookQuerySet(models.QuerySet["Book"]):
    def published(self) -> "BookQuerySet":
        return self

class OtherQuerySet(models.QuerySet["Book"]):
    def other(self) -> int:
        return 1

class SubclassedManager(models.Manager.from_queryset(BookQuerySet)): ...

class Book(models.Model):
    objects = SubclassedManager.from_queryset(OtherQuerySet)()

assert_type(Book.objects.other(), int)
assert_type(Book.objects.all(), OtherQuerySet)
# At runtime, the inherited `published` method calls `OtherQuerySet.published`, which is missing.
Book.objects.published()  # E: Object of class `SubclassedManager` has no attribute `published`
"#,
);

django_testcase!(
    test_manager_from_queryset_subclass_instance,
    r#"
from typing import assert_type
from django.db import models

class BookQuerySet(models.QuerySet["Book"]):
    def published(self) -> "BookQuerySet":
        return self

class BookManager(models.Manager.from_queryset(BookQuerySet)):
    def recent(self) -> BookQuerySet:
        return self.published()

    def visible(self) -> BookQuerySet:
        return self.get_queryset().published()

class Book(models.Model):
    objects = BookManager()

def f(manager: BookManager) -> None:
    assert_type(manager.published(), BookQuerySet)

assert_type(BookManager().published(), BookQuerySet)
assert_type(BookManager().all(), BookQuerySet)
assert_type(BookManager().db_manager(), BookManager)
BookManager().delete()  # E: Object of class `BookManager` has no attribute `delete`
"#,
);

// A subclass that replaces an inherited manager gets a manager bound to itself. `ClassVar` and
// `Final` keep their meaning through an inherited annotation, including inside `Annotated`.
django_testcase!(
    test_manager_replacement_inherits_qualifiers,
    r#"
from typing import Annotated, Any, ClassVar, Final, Protocol, assert_type
from django.db import models

class CustomManager(models.Manager): ...

class HasManager(Protocol):
    records: models.Manager[Any]

class HasCustomManager(Protocol):
    records: CustomManager

def accept_model(model: HasManager) -> None: ...
def accept_custom_model(model: HasCustomManager) -> None: ...

class Q(models.QuerySet["Base"]):
    def active(self) -> int:
        return 1

class Base(models.Model):
    records: ClassVar[models.Manager["Base"]] = models.Manager()
    plain: Annotated[models.Manager["Base"], "doc"] = models.Manager()
    documented: ClassVar[Annotated[models.Manager["Base"], "doc"]] = models.Manager()
    locked: Final[models.Manager["Base"]] = models.Manager()
    locked_documented: Final[Annotated[models.Manager["Base"], "doc"]] = models.Manager()

class Child(Base):
    records = CustomManager()
    plain = Q.as_manager()
    documented = Q.as_manager()
    locked = Q.as_manager()  # E: `locked` is declared as final in parent class `Base`
    locked_documented = Q.as_manager()  # E: `locked_documented` is declared as final in parent class `Base`

assert_type(Child.records, CustomManager[Child])
assert_type(Child.documented.get(), Child)
assert_type(Child.documented.active(), int)
assert_type(Child.plain.get(), Child)
assert_type(Child.plain.active(), int)
assert_type(Child.locked.get(), Child)
Child.locked = Child.locked  # E: Cannot set field `locked`
Child.locked_documented = Child.locked_documented  # E: Cannot set field `locked_documented`

class GrandChild(Child):
    records = models.Manager()
    documented = Q.as_manager()

assert_type(GrandChild.records.get(), GrandChild)
assert_type(GrandChild.documented.get(), GrandChild)
accept_custom_model(Child)
accept_model(GrandChild)
"#,
);

// Django lets an instance shadow its model's manager, because the manager descriptor has no
// `__set__`. A manager the model declares `ClassVar` cannot be set through an instance.
django_testcase!(
    test_manager_instance_assignment,
    r#"
from typing import ClassVar, assert_type
from django.db import models

class Q(models.QuerySet["Declared"]): ...

class Implicit(models.Model):
    def reset(self) -> None:
        self.objects = Q.as_manager()

class Declared(models.Model):
    objects: ClassVar[models.Manager["Declared"]] = models.Manager()

    def reset(self) -> None:
        self.objects = Q.as_manager()  # E: `objects`

Declared().objects = Declared.objects  # E: `objects`

class Ordinary:
    records = Q.as_manager()

assert_type(Ordinary.records.get(), Declared)
"#,
);

// A manager that a subclass replaces with an incompatible one types the subclass's uses either
// way. Only its class access differs from the parent's, which `bad-override-descriptor` reports.
django_testcase!(
    test_incompatible_manager_replacement_uses,
    r#"
from typing import ClassVar, TypeVar
from django.db import models

M = TypeVar("M", bound=models.Model, covariant=True)

class CustomManager(models.Manager[M]):
    def custom(self) -> int:
        return 1

class Parent(models.Model):
    objects: ClassVar[CustomManager["Parent"]] = CustomManager()

class Child(Parent):
    objects: ClassVar[models.Manager["Child"]] = models.Manager()

Child.objects.custom()  # E: Object of class `Manager` has no attribute `custom`
"#,
);

testcase!(
    test_incompatible_manager_replacement,
    django_env().enable_bad_override_descriptor_error(),
    r#"
from typing import ClassVar, TypeVar
from django.db import models

M = TypeVar("M", bound=models.Model, covariant=True)

class CustomManager(models.Manager[M]):
    def custom(self) -> int:
        return 1

class DeclaredParent(models.Model):
    objects: ClassVar[CustomManager["DeclaredParent"]] = CustomManager()

class Replaced(DeclaredParent):
    objects: ClassVar[models.Manager["Replaced"]] = models.Manager()  # E: parent class `DeclaredParent`

class Middle(DeclaredParent):
    objects = CustomManager()

class ReplacedInherited(Middle):
    objects: ClassVar[models.Manager["ReplacedInherited"]] = models.Manager()  # E: parent class `Middle`

class Other(models.Model): ...

class WrongModel(DeclaredParent):
    objects: ClassVar[CustomManager[Other]] = CustomManager()  # E: parent class `DeclaredParent`
"#,
);
