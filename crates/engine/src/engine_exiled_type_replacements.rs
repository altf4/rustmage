//! Each successful exile of a permanent can replace it with a matching library card.
use super::*;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ExileReceipt {
    pub exiled: ObjectRef,
    pub controller: Player,
    pub kinds: u16,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Replacements {
    remaining: legality_work::Rows<ExileReceipt>,
    pub revealed: legality_work::Rows<ObjectRef>,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Replacements {
    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + std::mem::size_of_val(self.remaining.as_slice())
            + std::mem::size_of_val(self.revealed.as_slice())
    }
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn start_exiled_type_replacements(&mut self, item: &SpellView) {
        let mut targets = Vec::new();
        for bound in &item.targets {
            if self.same_target_object(*bound)
                && let Some(object) = bound.object
                && self.on_battlefield(object.card)
                && !targets.contains(&object)
            {
                targets.push(object);
            }
        }
        let moves: Vec<_> = targets
            .iter()
            .map(|object| self.entry_move(object.card, Zone::Exile, false))
            .collect();
        if !moves.is_empty() {
            self.stage_exile_for_type_replacements(moves);
        }
    }

    pub(super) fn remember_exiled_type_receipts(&mut self, receipts: Vec<ExileReceipt>) {
        if !receipts.is_empty() {
            self.state
                .resolving
                .as_mut()
                .unwrap()
                .exiled_type_replacements = Some(Box::new(Replacements {
                remaining: receipts.into(),
                revealed: Default::default(),
            }));
        }
    }

    pub(super) fn exiled_type_candidates(&self, player: Player) -> impl Iterator<Item = ObjectRef> {
        self.state
            .resolving
            .as_ref()
            .unwrap()
            .exiled_type_replacements
            .as_ref()
            .into_iter()
            .flat_map(|sequence| sequence.remaining.iter())
            .filter(move |receipt| receipt.controller == player)
            .map(|receipt| receipt.exiled)
    }

    pub(super) fn advance_exiled_type_replacements(&mut self) -> bool {
        let resolution = self.state.resolving.as_mut().unwrap();
        let Some(sequence) = resolution.exiled_type_replacements.as_mut() else {
            return false;
        };
        if resolution.choice.is_some() {
            return true;
        }
        sequence.revealed.clear();
        let active = self.state.active;
        let player = if sequence
            .remaining
            .iter()
            .any(|receipt| receipt.controller == active)
        {
            active
        } else {
            active.other()
        };
        let mut controlled = sequence
            .remaining
            .iter()
            .filter(|receipt| receipt.controller == player);
        let Some(receipt) = controlled.next().copied() else {
            self.state
                .resolving
                .as_mut()
                .unwrap()
                .exiled_type_replacements = None;
            return false;
        };
        if controlled.next().is_none() {
            self.replace_exiled_type_permanent(player, receipt.exiled);
            return true;
        }
        let item = self.state.resolving.as_ref().unwrap().item.clone();
        let players = if player == item.controller {
            PlayerSet::Controller
        } else {
            PlayerSet::Opponent
        };
        self.start_effect_choice(
            &item,
            EffectChoiceKind::OrderExiledTypeReplacements,
            players,
            evidence::cost(0).filter,
            1,
            None,
        );
        true
    }

    pub(super) fn replace_exiled_type_permanent(&mut self, player: Player, object: ObjectRef) {
        let sequence = self
            .state
            .resolving
            .as_mut()
            .unwrap()
            .exiled_type_replacements
            .as_mut()
            .unwrap();
        let index = sequence
            .remaining
            .iter()
            .position(|receipt| receipt.exiled == object && receipt.controller == player)
            .expect("selected exact exile receipt");
        let receipt = sequence.remaining.remove(index);
        let mut revealed = Vec::new();
        let mut matching = None;
        for card in self.state.players[player.index()]
            .library
            .iter()
            .rev()
            .copied()
        {
            let library_object = &self.state.objects[card as usize];
            if library_object.zone != Zone::Library || !library_object.is_card() {
                continue;
            }
            revealed.push(self.object_ref(card));
            let kinds = self.current_kinds(card);
            if kinds & receipt.kinds != 0 {
                // A Kindred spell can share its card type and stop the reveal,
                // but an instant or sorcery cannot enter the battlefield.
                if kinds & (4 | 8) == 0 && kinds & crate::cards::PERMANENT_KINDS != 0 {
                    matching = Some(card);
                }
                break;
            }
        }
        for object in &revealed {
            let card = &self.state.objects[object.card as usize];
            self.record_zone_reveal(card.card, card.owner, Zone::Library);
        }
        if let Some(card) = matching {
            self.state
                .resolving
                .as_mut()
                .unwrap()
                .exiled_type_replacements
                .as_mut()
                .unwrap()
                .revealed = revealed.into();
            let mut movement = self.entry_move(card, Zone::Battlefield, false);
            movement.controller = player;
            movement.public_origin = true;
            self.stage_entries(vec![movement], Some(player));
        } else {
            if let [only] = revealed.as_slice()
                && self.library_card_position(player, 1).is_none()
            {
                self.remember_library_top(player, *only);
            }
            self.shuffle_library_cards(player);
        }
    }
}
