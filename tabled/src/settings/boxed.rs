use crate::grid::config::Entity;

use super::{CellOption, TableOption};

/// A [`TableOption`] that can be passed to [`Table::with`](crate::Table::with)
/// as a `Box<dyn DynTableOption<R, C, D>>`.
pub trait DynTableOption<R, C, D>: TableOption<R, C, D> {
    #[doc(hidden)]
    fn change_boxed(self: Box<Self>, records: &mut R, cfg: &mut C, dimension: &mut D);
}

impl<R, C, D, T: TableOption<R, C, D>> DynTableOption<R, C, D> for T {
    fn change_boxed(self: Box<Self>, records: &mut R, cfg: &mut C, dimension: &mut D) {
        (*self).change(records, cfg, dimension);
    }
}

impl<R, C, D> TableOption<R, C, D> for Box<dyn DynTableOption<R, C, D> + '_> {
    fn change(self, records: &mut R, cfg: &mut C, dimension: &mut D) {
        self.change_boxed(records, cfg, dimension);
    }

    fn hint_change(&self) -> Option<Entity> {
        (**self).hint_change()
    }
}

/// A cloneable [`CellOption`] that can be passed to [`Table::modify`](crate::Table::modify)
/// as a `Box<dyn DynCellOption<R, C>>`.
pub trait DynCellOption<R, C>: CellOption<R, C> {
    #[doc(hidden)]
    fn change_boxed(self: Box<Self>, records: &mut R, cfg: &mut C, entity: Entity);

    #[doc(hidden)]
    fn clone_boxed<'a>(&self) -> Box<dyn DynCellOption<R, C> + 'a>
    where
        Self: 'a;
}

impl<R, C, T: CellOption<R, C> + Clone> DynCellOption<R, C> for T {
    fn change_boxed(self: Box<Self>, records: &mut R, cfg: &mut C, entity: Entity) {
        (*self).change(records, cfg, entity);
    }

    fn clone_boxed<'a>(&self) -> Box<dyn DynCellOption<R, C> + 'a>
    where
        Self: 'a,
    {
        Box::new(self.clone())
    }
}

impl<'a, R: 'a, C: 'a> Clone for Box<dyn DynCellOption<R, C> + 'a> {
    fn clone(&self) -> Self {
        (**self).clone_boxed()
    }
}

impl<R, C> CellOption<R, C> for Box<dyn DynCellOption<R, C> + '_> {
    fn change(self, records: &mut R, cfg: &mut C, entity: Entity) {
        self.change_boxed(records, cfg, entity);
    }

    fn hint_change(&self) -> Option<Entity> {
        (**self).hint_change()
    }
}
