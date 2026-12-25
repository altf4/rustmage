#![allow(
    clippy::box_collection,
    reason = "Rare casualty declarations use one pointer in ordinary announcements"
)]
//! Optional casualty declarations, exact sacrificed costs and independent on-cast packets.
use super::*;
use crate::cards::{CasualtySpec, StaticAbilityFragment};

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct CasualtyGrant {
    pub source: ObjectRef,
    pub definition: Card,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub printed: bool,
    pub group: u16,
    pub fragment: u16,
    pub minimum: u16,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub variable: bool,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CasualtyDeclaration {
    pub grant: CasualtyGrant,
    pub declared: bool,
    pub pay: bool,
    pub sacrifice: Option<ObjectRef>,
    pub paid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<u32>,
}
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
pub(super) fn bytes(rows: &Option<Box<legality_work::Rows<CasualtyDeclaration>>>) -> usize {
    rows.as_ref().map_or(0, |v| {
        std::mem::size_of::<Vec<CasualtyDeclaration>>()
            + v.len() * std::mem::size_of::<CasualtyDeclaration>()
    })
}
fn printed_casualty(card: Card) -> Option<CasualtySpec> {
    crate::cards::authored::rules(card)?.extras.casualty
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl CasualtyDeclaration {
    fn new(grant: CasualtyGrant) -> Self {
        Self {
            grant,
            declared: false,
            pay: false,
            sacrifice: None,
            paid: false,
            x: None,
        }
    }

    pub(super) fn minimum_power(&self) -> i128 {
        self.x
            .map_or_else(|| i128::from(self.grant.minimum), i128::from)
    }

    fn needs_x(&self) -> bool {
        self.grant.variable && self.declared && self.pay && self.x.is_none()
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Announcement {
    pub(super) fn needs_casualty_x(&self) -> bool {
        self.casualty
            .as_deref()
            .is_some_and(|rows| rows.iter().any(CasualtyDeclaration::needs_x))
    }

    pub(super) fn choose_casualty_x(&mut self, x: u32) {
        self.casualty
            .as_mut()
            .or_rollback("casualty")
            .iter_mut()
            .find(|row| row.needs_x())
            .or_rollback("undeclared casualty X")
            .x = Some(x);
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn casualty_grants(
        &self,
        player: Player,
        card: Card,
        spell: ObjectRef,
    ) -> Vec<CasualtyDeclaration> {
        let mut rows = Vec::new();
        if let Some(spec) = printed_casualty(card) {
            let (minimum, variable) = match spec {
                CasualtySpec::Fixed(minimum) => (minimum, false),
                CasualtySpec::VariableNonlegendaryLoyalty => (0, true),
            };
            rows.push(CasualtyDeclaration::new(CasualtyGrant {
                source: spell,
                definition: card,
                printed: true,
                group: 0,
                fragment: 0,
                minimum,
                variable,
            }));
        }
        if !self.has_granted_casualty(player, card) {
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
                    if let StaticAbilityFragment::ControlledSpellsCasualty { kinds, minimum } = *f
                        && card.kind_mask() & kinds != 0
                        && evaluation
                            .as_ref()
                            .is_none_or(|e| e.group_available(self.object_ref(id), group))
                    {
                        rows.push(CasualtyDeclaration::new(CasualtyGrant {
                            source: self.object_ref(id),
                            definition: o.card,
                            printed: false,
                            group: u16::try_from(group).capacity("static group index"),
                            fragment: u16::try_from(fragment).capacity("static fragment index"),
                            minimum,
                            variable: false,
                        }));
                    }
                }
            }
        }
        rows
    }
    pub(super) fn has_casualty(&self, player: Player, card: Card) -> bool {
        printed_casualty(card).is_some() || self.has_granted_casualty(player, card)
    }

    fn has_granted_casualty(&self, player: Player, card: Card) -> bool {
        card.kind_mask() & 12 != 0 && self.state.static_sources.iter().any(|&id| {
            self.state.objects[id as usize].controller == player && self.active_rule_fragment(id, |f| matches!(f, StaticAbilityFragment::ControlledSpellsCasualty {kinds,..} if card.kind_mask() & kinds != 0))
        })
    }
    pub(super) fn casualty_declarations(
        &self,
        item: &SpellView,
    ) -> Option<Box<legality_work::Rows<CasualtyDeclaration>>> {
        if item.kind != StackKind::Spell || item.is_copy {
            return None;
        }
        let source = item.source?;
        let rows = self.casualty_grants(item.controller, source.card, source.object);
        (!rows.is_empty()).then(|| Box::new(rows.into()))
    }
    pub(super) fn choose_casualty(&mut self, pay: bool) {
        let a = self.state.active_announcement_mut();
        let row = a
            .casualty
            .as_mut()
            .or_rollback("casualty")
            .iter_mut()
            .find(|r| !r.declared)
            .or_rollback("choose casualty");
        row.declared = true;
        row.pay = pay;
        self.continue_announcement_choices(false);
    }
    pub(super) fn queue_casualty_copies(&mut self, a: &Announcement) {
        if a.item.kind != StackKind::Spell || a.item.is_copy {
            return;
        }
        let Some(rows) = a.casualty.as_deref() else {
            return;
        };
        let evaluation = rows
            .iter()
            .any(|row| row.paid && !row.grant.printed)
            .then(|| ability_evaluation::evaluate_if_needed(self))
            .flatten();
        for row in rows
            .iter()
            .filter(|row| row.paid && row.sacrifice.is_some())
        {
            let grant = row.grant;
            if self.object_ref(grant.source.card) != grant.source {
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
            trigger.kind = StackKind::CasualtyCopy;
            trigger.x = row.x;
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
