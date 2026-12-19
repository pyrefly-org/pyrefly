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
    test_auto_created_through_model_fields,
    r#"
from typing import assert_type
from django.db import models

class Author(models.Model): ...

class Book(models.Model):
    authors = models.ManyToManyField(Author)

row = Book.authors.through.objects.get()
assert_type(row.book, Book)
assert_type(row.book_id, int)
assert_type(row.author, Author)
assert_type(row.author_id, int)
assert_type(row.id, int)
assert_type(row.pk, int)
row.bok_id  # E: Object of class `Model` has no attribute `bok_id`

instance_row = Book().authors.through.objects.get()
assert_type(instance_row.book_id, int)

reverse_row = Author.books.through.objects.get()
assert_type(reverse_row.book_id, int)
assert_type(reverse_row.author_id, int)
"#,
);

django_testcase!(
    test_explicit_through_model,
    r#"
from typing import assert_type
from django.db import models

class Author(models.Model): ...
class Membership(models.Model):
    book = models.ForeignKey("Book", on_delete=models.CASCADE)
    author = models.ForeignKey(Author, on_delete=models.CASCADE)

class Book(models.Model):
    authors = models.ManyToManyField(Author, through=Membership)

row = Book.authors.through.objects.get()
assert_type(row, Membership)
assert_type(row.book_id, int)
row.bok_id  # E: Object of class `Membership` has no attribute `bok_id`
"#,
);

django_testcase!(
    test_self_many_to_many_through_model_fields,
    r#"
from typing import assert_type
from django.db import models

class Person(models.Model):
    friends = models.ManyToManyField("self", symmetrical=False)

row = Person.friends.through.objects.get()
assert_type(row.from_person_id, int)
assert_type(row.to_person_id, int)
row.from_person_bogus_id  # E: Object of class `Model` has no attribute `from_person_bogus_id`
"#,
);
