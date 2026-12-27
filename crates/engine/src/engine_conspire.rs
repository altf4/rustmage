#![allow(
    clippy::box_collection,
    reason = "Rare conspire declarations use one pointer in ordinary announcements"
)]
//! Optional conspire declarations, exact paired tap costs and independent on-cast packets.
use super::*;
use crate::cards::StaticAbilityFragment;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ConspireGrant {
    pub source: ObjectRef,
    pub definition: Card,
    pub printed: bool,
    pub group: u16,
    pub fragment: u16,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ConspireDeclaration {
    pub grant: ConspireGrant,
    pub declared: bool,
    pub pay: bool,
    pub objects: Option<[ObjectRef; 2]>,
    pub paid: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn bytes(rows: &Option<Box<legality_work::Rows<ConspireDeclaration>>>) -> usize {
    rows.as_ref().map_or(0, |v| {
        std::mem::size_of::<Vec<ConspireDeclaration>>()
            + v.len() * std::mem::size_of::<ConspireDeclaration>()
    })
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    fn conspire_grants(
        &self,
        player: Player,
        card: Card,
        spell: ObjectRef,
    ) -> Vec<ConspireDeclaration> {
        let mut rows = Vec::new();
        if card.has_conspire() {
            rows.push(ConspireDeclaration {
                grant: ConspireGrant {
                    source: spell,
                    definition: card,
                    printed: true,
                    group: 0,
                    fragment: 0,
                },
                declared: false,
                pay: false,
                objects: None,
                paid: false,
            });
        }
        if !self.has_granted_conspire(player, card) {
            return rows;
        }
        let evaluation = ability_evaluation::evaluate_if_needed(self);
        for &id in &self.state.static_sources {
            let o = &self.state.objects[id as usize];
            if o.zone != Zone::Battlefield || o.controller != player {
                continue;
            }
            for (group, spec) in o.card.static_ability_groups().iter().enumerate() {
                for (fragment, f) in spec.fragments.iter().enumerate() {
                    if let StaticAbilityFragment::NoncreatureConspire = *f
                        && evaluation
                            .as_ref()
                            .is_none_or(|e| e.group_available(self.object_ref(id), group))
                    {
                        rows.push(ConspireDeclaration {
                            grant: ConspireGrant {
                                source: self.object_ref(id),
                                definition: o.card,
                                printed: false,
                                group: u16::try_from(group).capacity("static group index"),
                                fragment: u16::try_from(fragment).capacity("static fragment index"),
                            },
                            declared: false,
                            pay: false,
                            objects: None,
                            paid: false,
                        });
                    }
                }
            }
        }
        rows
    }
    pub(super) fn has_conspire(&self, player: Player, card: Card) -> bool {
        card.has_conspire() || self.has_granted_conspire(player, card)
    }
    fn has_granted_conspire(&self, player: Player, card: Card) -> bool {
        card.kind_mask() & 1 == 0
            && self.state.static_sources.iter().any(|&id| {
                self.state.objects[id as usize].controller == player
                    && self.active_rule_fragment(id, |f| {
                        matches!(f, StaticAbilityFragment::NoncreatureConspire)
                    })
            })
    }
    pub(super) fn conspire_declarations(
        &self,
        item: &SpellView,
    ) -> Option<Box<legality_work::Rows<ConspireDeclaration>>> {
        if item.kind != StackKind::Spell || item.is_copy {
            return None;
        }
        let rows = self.conspire_grants(item.controller, item.source?.card, item.source?.object);
        (!rows.is_empty()).then(|| Box::new(rows.into()))
    }
    pub(super) fn choose_conspire(&mut self, pay: bool) {
        let a = self.state.active_announcement_mut();
        let row = a
            .conspire
            .as_mut()
            .or_rollback("conspire")
            .iter_mut()
            .find(|r| !r.declared)
            .or_rollback("choose conspire");
        row.declared = true;
        row.pay = pay;
        self.continue_announcement_choices(false);
    }
    pub(super) fn queue_conspire_copies(&mut self, a: &Announcement) {
        if a.item.kind != StackKind::Spell || a.item.is_copy {
            return;
        }
        let Some(rows) = a.conspire.as_deref() else {
            return;
        };
        let evaluation = rows
            .iter()
            .any(|row| row.paid && !row.grant.printed)
            .then(|| ability_evaluation::evaluate_if_needed(self))
            .flatten();
        for row in rows.iter() {
            let grant = row.grant;
            if !row.paid
                || row.objects.is_none()
                || self.object_ref(grant.source.card) != grant.source
            {
                continue;
            }
            let source = &self.state.objects[grant.source.card as usize];
            let available = if grant.printed {
                source.zone == Zone::Stack
                    && a.item.source.is_some_and(|spell| {
                        spell.object == grant.source && spell.card == grant.definition
                    })
            } else {
                source.zone == Zone::Battlefield
                    && source.card == grant.definition
                    && source.controller == a.item.controller
                    && source
                        .card
                        .static_ability_groups()
                        .get(usize::from(grant.group))
                        .and_then(|g| g.fragments.get(usize::from(grant.fragment)))
                        .is_some()
                    && evaluation
                        .as_ref()
                        .is_none_or(|e| e.group_available(grant.source, usize::from(grant.group)))
            };
            if !available {
                continue;
            }
            let mut trigger = a.item.clone();
            trigger.id = self.next_stack_id();
            trigger.kind = StackKind::ConspireCopy;
            trigger.mode = None;
            trigger.targets.clear();
            trigger.target_type_slots = None;
            trigger.cast = None;
            trigger.is_copy = false;
            trigger.cast_event = None;
            trigger.mana_copy_sources = None;
            trigger.mana_provenance = None;
            trigger.copy_event = Some(Box::new(CopyEvent {
                spell: a.item.clone(),
                amount: 1,
            }));
            self.state.pending_triggers.push(trigger);
        }
    }
}
