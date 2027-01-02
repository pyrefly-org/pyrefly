/*
 * Copyright (c) Meta Platforms, Inc. and affiliates.
 *
 * This source code is licensed under the MIT license found in the
 * LICENSE file in the root directory of this source tree.
 */

use crate::django_testcase;

django_testcase!(
    test_many_to_many_keyword_target,
    r#"
from typing import assert_type
from django.db import models
from django.db.models.fields.related_descriptors import ManyRelatedManager

class Author(models.Model): ...

class Book(models.Model):
    authors = models.ManyToManyField(to="Author", related_name="books")

assert_type(Book().authors, ManyRelatedManager[Author, models.Model])
assert_type(Author().books, ManyRelatedManager[Book, models.Model])
"#,
);

django_testcase!(
    test_basic,
    r#"
from django.db.models.query import QuerySet
from django.db.models.fields.related_descriptors import ManyRelatedManager
from typing import assert_type
from django.db import models

class Author(models.Model):
    name = models.CharField(max_length=100)

class Book(models.Model):
    title = models.CharField(max_length=200)
    authors = models.ManyToManyField(Author, related_name='books')

book = Book()
assert_type(book.authors, ManyRelatedManager[Author, models.Model])
assert_type(book.authors.all(), QuerySet[Author, Author]) 

assert_type(book.authors.filter(name="Bob"), QuerySet[Author, Author])
assert_type(book.authors.create(name="Alice"), Author) 

book.authors.add("wrong type") # E: Argument `Literal['wrong type']` is not assignable to parameter `*objs` with type `Author | int` 
"#,
);

django_testcase!(
    test_add_remove_set_with_uuid_pk,
    r#"
import uuid
from django.db import models

class Author(models.Model):
    id = models.UUIDField(primary_key=True, default=uuid.uuid4)

class Book(models.Model):
    authors = models.ManyToManyField(Author)

book = Book()
author_id = uuid.uuid4()
book.authors.add(author_id)
book.authors.remove(author_id)
book.authors.set([author_id])
book.authors.add(42)  # E: Argument `Literal[42]` is not assignable to parameter `*objs` with type `Author | UUID`
"#,
);

django_testcase!(
    test_through_model,
    r#"
from typing import assert_type
from django.db import models
from django.db.models.fields.related_descriptors import ManyRelatedManager, ManyToManyDescriptor

class Author(models.Model): ...

class Editorship(models.Model):
    book = models.ForeignKey("Book", on_delete=models.CASCADE)
    editor = models.ForeignKey(Author, on_delete=models.CASCADE)

class Book(models.Model):
    authors = models.ManyToManyField(Author, through="Authorship", related_name="books")
    editors = models.ManyToManyField(Author, through=Editorship, related_name="edited")
    reviewers = models.ManyToManyField(Author, through="reviews.Review", related_name="+")

class Authorship(models.Model):
    book = models.ForeignKey(Book, on_delete=models.CASCADE)
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

assert_type(Book().authors, ManyRelatedManager[Author, Authorship])
assert_type(Book().authors.through, type[Authorship])
assert_type(Book().editors, ManyRelatedManager[Author, Editorship])
assert_type(Author().books, ManyRelatedManager[Book, Authorship])
assert_type(Author().edited, ManyRelatedManager[Book, Editorship])
# The descriptor that class access returns also names both models, from strings too.
assert_type(Book.authors, ManyToManyDescriptor[Author, Authorship])
assert_type(Book.editors, ManyToManyDescriptor[Author, Editorship])
assert_type(Book.authors.through, type[Authorship])
# A through model that is not in scope falls back to `Model`.
assert_type(Book().reviewers, ManyRelatedManager[Author])
"#,
);

// A target named by a string is resolved for class access as well as for instances.
django_testcase!(
    test_string_target,
    r#"
from typing import assert_type

from django.db import models
from django.db.models.fields.related_descriptors import ManyRelatedManager, ManyToManyDescriptor

class Book(models.Model):
    authors = models.ManyToManyField("Author", through="Authorship")

class Author(models.Model): ...

class Authorship(models.Model):
    book = models.ForeignKey(Book, on_delete=models.CASCADE)
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

assert_type(Book.authors, ManyToManyDescriptor[Author, Authorship])
assert_type(Book().authors, ManyRelatedManager[Author, Authorship])
"#,
);

// A `through` argument that is not a literal model name contributes the model that its value is an
// instance of, and the stub's default when it is not a model class.
django_testcase!(
    test_through_expression,
    r#"
from typing import Any, assert_type

from django.db import models
from django.db.models.fields.related_descriptors import ManyRelatedManager, ManyToManyDescriptor

class Author(models.Model): ...

class Authorship(models.Model):
    book = models.ForeignKey("Book", on_delete=models.CASCADE)
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

def authorship() -> type[Authorship]: ...
def dynamic() -> Any: ...

alias = authorship()
label = "Authorship"

class Book(models.Model):
    call = models.ManyToManyField(Author, through=authorship(), related_name="call")
    variable = models.ManyToManyField(Author, through=alias, related_name="variable")
    dynamic = models.ManyToManyField(Author, through=dynamic(), related_name="dynamic")
    constant = models.ManyToManyField(Author, through=label, related_name="constant")
    none = models.ManyToManyField(Author, through=None, related_name="none")

assert_type(Book.call, ManyToManyDescriptor[Author, Authorship])
assert_type(Book().call, ManyRelatedManager[Author, Authorship])
assert_type(Author().call, ManyRelatedManager[Book, Authorship])
assert_type(Book.variable, ManyToManyDescriptor[Author, Authorship])
assert_type(Book().variable, ManyRelatedManager[Author, Authorship])
assert_type(Author().variable, ManyRelatedManager[Book, Authorship])
assert_type(Book.dynamic, ManyToManyDescriptor[Author, Any])
assert_type(Book().dynamic, ManyRelatedManager[Author, Any])
assert_type(Author().dynamic, ManyRelatedManager[Book, Any])
assert_type(Book.constant, ManyToManyDescriptor[Author])
assert_type(Book().constant, ManyRelatedManager[Author])
assert_type(Book().none, ManyRelatedManager[Author])
"#,
);

// An annotation supplies the field's models itself.
django_testcase!(
    test_through_annotation,
    r#"
from typing import Any, assert_type

from django.db import models
from django.db.models.fields.related_descriptors import ManyRelatedManager, ManyToManyDescriptor

class Author(models.Model): ...

def dynamic() -> Any: ...

class Book(models.Model):
    authors: models.ManyToManyField[Author, "Authorship"] = models.ManyToManyField(Author, through=dynamic())

class Authorship(models.Model): ...

assert_type(Book.authors, ManyToManyDescriptor[Author, Authorship])
assert_type(Book().authors, ManyRelatedManager[Author, Authorship])
"#,
);
