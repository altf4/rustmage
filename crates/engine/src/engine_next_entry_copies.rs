//! Source-independent copy replacements that apply across a simultaneous entry.
use super::*;
use ability_world::CharacteristicWorld;
use entries::EntryMove;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct NextEntryCopyView {
    pub effect: u64,
    pub model: ObjectRef,
    pub kinds: u16,
    /// Copiable characteristics frozen before this exact model left the battlefield.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_known: Option<CopyRecipe>,
}

impl NextEntryCopyView {
    fn model_is_present<W: CharacteristicWorld + ?Sized>(self, world: &W) -> bool {
        world.reference(self.model.card) == self.model
            && world.object(self.model.card).zone == Zone::Battlefield
    }

    pub(super) fn blueprint<W: CharacteristicWorld + ?Sized>(
        self,
        world: &W,
        live: impl FnOnce(ObjectRef) -> CopyRecipe,
    ) -> CopyRecipe {
        if self.model_is_present(world) {
            live(self.model)
        } else {
            self.last_known
                .expect("the unavailable exact model was sampled before leaving")
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn rows<W: CharacteristicWorld + ?Sized>(world: &W) -> &[NextEntryCopyView] {
    world
        .roles()
        .and_then(|roles| roles.next_entry_copies.as_ref())
        .map_or(&[], |rows| rows.as_slice())
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn applicable<'a, W: CharacteristicWorld + ?Sized>(
    world: &'a W,
    movement: &EntryMove,
    preview: impl FnOnce(&EntryMove) -> Option<ObjectView>,
) -> Vec<&'a NextEntryCopyView> {
    let rows = rows(world);
    if rows.is_empty()
        || movement.destination != Zone::Battlefield
        || movement.before.zone == Zone::Battlefield
        || movement.skipped
    {
        return Vec::new();
    }
    let kinds = if movement.requires_characteristic_preview(world) {
        preview(&movement.replacement_preview()).map_or_else(|| movement.entry_kinds(), |v| v.kinds)
    } else {
        movement.entry_kinds()
    };
    rows.iter()
        .filter(|row| {
            kinds & row.kinds != 0
                && movement
                    .copy_preparation
                    .as_ref()
                    .is_none_or(|p| !p.external.contains(&row.effect))
        })
        .collect()
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn current_index<W: CharacteristicWorld + ?Sized>(
    world: &W,
    moves: &[EntryMove],
    active: Player,
    preview: impl Fn(&EntryMove) -> Option<ObjectView>,
) -> Option<usize> {
    moves
        .iter()
        .enumerate()
        .filter(|(_, m)| entry_copies::needs_copy(m) || !applicable(world, m, &preview).is_empty())
        .min_by_key(|(index, m)| (m.controller != active, *index))
        .map(|(index, _)| index)
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn apply(movement: &mut EntryMove, row: NextEntryCopyView, recipe: CopyRecipe) {
    if movement.face_down.is_some() {
        movement
            .copy_preparation
            .get_or_insert_default()
            .masked_recipe = Some(Box::new(recipe));
    } else {
        entry_copies::replace_blueprint(movement, recipe);
    }
    let copy = movement.copy_preparation.as_mut().unwrap();
    copy.origin = Some(row.model);
    copy.external.push(row.effect);
}

fn used(effect: u64, moves: &[EntryMove]) -> bool {
    moves.iter().any(|m| {
        m.copy_preparation
            .as_ref()
            .is_some_and(|p| p.external.contains(&effect))
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn any_used<W: CharacteristicWorld + ?Sized>(world: &W, moves: &[EntryMove]) -> bool {
    rows(world).iter().any(|row| used(row.effect, moves))
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn retire_used(roles: &mut roles::RoleState, moves: &[EntryMove]) {
    if let Some(rows) = &mut roles.next_entry_copies
        && rows.iter().any(|row| used(row.effect, moves))
    {
        rows.retain(|row| !used(row.effect, moves));
        if rows.is_empty() {
            roles.next_entry_copies = None;
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn watches<W: CharacteristicWorld + ?Sized>(world: &W, object: ObjectRef) -> bool {
    rows(world).iter().any(|row| row.model == object)
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn freeze(roles: &mut roles::RoleState, object: ObjectRef, recipe: CopyRecipe) {
    if let Some(rows) = &mut roles.next_entry_copies {
        for row in rows.iter_mut().filter(|row| row.model == object) {
            row.last_known = Some(recipe);
        }
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn next_entry_copy_view(&self) -> Vec<NextEntryCopyView> {
        rows(self)
            .iter()
            .copied()
            .map(|mut row| {
                if row.model_is_present(self) {
                    row.last_known = None;
                }
                row
            })
            .collect()
    }
    pub(super) fn register_next_entry_copy(&mut self, model: ObjectRef, kinds: u16) {
        let roles = self.state.roles.get_or_insert_default();
        let effect = roles.next_acquisition();
        roles
            .next_entry_copies
            .get_or_insert_default()
            .push(NextEntryCopyView {
                effect,
                model,
                kinds,
                last_known: None,
            });
    }
    pub(super) fn capture_next_entry_copy_departure(&mut self, before: &ObjectView) {
        if before.zone == Zone::Battlefield && watches(self, before.reference) {
            let recipe = self.copiable_recipe(before.reference);
            freeze(self.state.roles.as_mut().unwrap(), before.reference, recipe);
        }
    }
    pub(super) fn apply_next_entry_copy(&mut self, index: usize, effect: u64) {
        let row = *rows(self).iter().find(|row| row.effect == effect).unwrap();
        let recipe = row.blueprint(self, |object| self.copiable_recipe(object));
        apply(
            &mut self.state.entry_batch.as_mut().unwrap().moves[index],
            row,
            recipe,
        );
    }
}
