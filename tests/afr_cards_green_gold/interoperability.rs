use crate::support::{put, scenario, spawn};
use rustmage::policy::smoke_index_from_observation;
use rustmage_core::{cards::*, engine::*};

// Contiguous physical IDs reserved in the AFR linkage plan. The reprint has
// its existing identity and is outside this new-card range.
pub(super) const PHYSICAL_IDS: std::ops::RangeInclusive<u16> = 8593..=8658;

pub(super) fn take(game: &mut Game, action: Action) {
    let view = game.observe(game.actor().unwrap());
    let index = view
        .actions
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?} during {}", view.decision));
    apply_observed(game, &view, index);
}

pub(super) fn apply_observed(game: &mut Game, view: &Observation, index: usize) {
    let action = view.actions[index].clone();
    let original = game.snapshot();
    let mut raw = game.clone();
    assert_eq!(
        raw.apply(view.viewer.other(), action.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(raw.snapshot(), original);
    raw.apply(view.viewer, action).unwrap();
    game.apply_index(view.viewer, view.revision, index).unwrap();
    assert_eq!(raw.snapshot(), game.snapshot());
    raw.restore(&original).unwrap();
    assert_eq!(
        raw.apply_index(view.viewer, view.revision, index),
        Err(Error::StaleRevision)
    );
    assert_eq!(raw.snapshot(), original);
    raw.apply_index(view.viewer, raw.revision(), index).unwrap();
    assert_eq!(raw.snapshot(), game.snapshot());
}

#[test]
fn every_linked_identity_round_trips_in_a_deck_and_preserves_opening_hand_privacy() {
    for owner in [Player::P0, Player::P1] {
        let mut previous_hidden_view = None;
        for id in PHYSICAL_IDS {
            let physical = Card::from_catalogue_id(id);
            assert!(physical.is_supported(), "unlinked ID {id}");
            assert_eq!(Card::from_name(physical.identity()), Some(physical));
            let mut decks = [vec![Card::Forest; 7], vec![Card::Forest; 7]];
            decks[owner.index()] = vec![physical; 7];
            let mut game = Game::new(Config {
                decks,
                starting_player: owner,
                seed: 701,
                deck_rules: DeckRules::Freeform,
            })
            .unwrap();
            let mine = game.observe(owner);
            let hand: Vec<_> = mine
                .objects
                .iter()
                .filter(|card| card.zone == Zone::Hand)
                .collect();
            assert_eq!(hand.len(), 7, "{physical:?}");
            assert!(
                hand.iter()
                    .all(|object| object.card == physical && object.owner == owner)
            );
            let theirs = game.observe(owner.other());
            assert!(theirs.actions.is_empty());
            assert!(
                theirs
                    .objects
                    .iter()
                    .all(|object| object.owner != owner || object.zone != Zone::Hand)
            );
            let hidden = serde_json::to_value(theirs).unwrap();
            if let Some(previous) = previous_hidden_view.replace(hidden.clone()) {
                assert_eq!(previous, hidden, "opposing view disclosed {physical:?}");
            }
            let keep = mine
                .actions
                .iter()
                .position(|a| *a == Action::Keep)
                .unwrap();
            apply_observed(&mut game, &mine, keep);
            assert_eq!(game.actor(), Some(owner.other()));
        }
    }
}

fn starts_cast(action: &Action, object: CardId) -> bool {
    matches!(action, Action::AnnounceCast { card }
        | Action::BeginCast { card, .. }
        | Action::Cast { card, .. } if *card == object)
}

pub(super) fn cast_fixture(player: Player, physical: Card) -> (Game, CardId) {
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Spectral Sailor",
        Zone::Battlefield,
    );
    put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Anthem of Champions",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    for name in ["Hill Giant", "Opt", "Forest"] {
        put(&mut game, player, name, Zone::Graveyard);
    }
    let object = spawn(&mut game, player, physical, Zone::Hand);
    game.state.players[player.index()].mana = [0; 6];
    (game, object)
}

pub(super) fn continue_decision(game: &mut Game, view: &Observation) {
    let next = if view.decision == "priority" {
        view.actions
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap()
    } else {
        smoke_index_from_observation(view, &view.actions)
    };
    apply_observed(game, view, next);
}

pub(super) fn finish_resolution(game: &mut Game) {
    for _ in 0..64 {
        let view = game.observe(game.actor().unwrap());
        if view.decision == "priority" && view.stack.is_empty() && view.resolving.is_none() {
            return;
        }
        continue_decision(game, &view);
    }
    panic!("resolution did not finish");
}

#[test]
fn every_hand_spell_checks_funding_and_replays_to_the_same_public_cost_and_destination() {
    for id in PHYSICAL_IDS {
        let physical = Card::from_catalogue_id(id);
        let player = [Player::P0, Player::P1][usize::from(id % 2)];
        let (mut game, card) = cast_fixture(player, physical);
        let original = game.object_ref(card);
        assert!(
            !game
                .observe(player)
                .actions
                .iter()
                .any(|action| starts_cast(action, card)),
            "unfunded {physical:?}"
        );
        // Supply only the printed cost and, for variable costs, three additional mana.
        let (mut budget, generic) = physical.cost();
        budget[5] += generic + 3 * u32::from(physical.x_symbols());
        game.state.players[player.index()].mana = budget;
        let before = game.observe(player);
        assert!(
            before
                .objects
                .iter()
                .any(|o| o.reference == original && o.zone == Zone::Hand)
        );
        assert!(
            game.observe(player.other())
                .objects
                .iter()
                .all(|o| o.id != card)
        );
        let route = before
            .actions
            .iter()
            .position(|a| *a == Action::AnnounceCast { card })
            .or_else(|| before.actions.iter().position(|a| starts_cast(a, card)))
            .unwrap_or_else(|| panic!("funded {physical:?} has no cast route"));
        apply_observed(&mut game, &before, route);

        let mut committed = false;
        let mut settled = false;
        for _ in 0..64 {
            let actor = game.actor().unwrap();
            let view = game.observe(actor);
            if !committed
                && let Some(spell) = view.stack.iter().find(|packet| {
                    packet.kind == StackKind::Spell
                        && packet
                            .source_identity()
                            .is_some_and(|(source, definition)| {
                                source.card == card && definition == physical
                            })
                })
            {
                let (incarnation, _) = spell.source_identity().unwrap();
                assert_ne!(incarnation, original, "{physical:?}");
                assert!(!spell.is_copy);
                assert_eq!(spell.controller, player);
                let receipt = spell.cast.unwrap();
                assert_eq!(receipt.origin, Zone::Hand);
                assert_eq!(receipt.method, CastMethod::Normal);
                for (color, available) in budget.into_iter().enumerate() {
                    assert_eq!(
                        view.players[player.index()].mana[color] + receipt.payment[color],
                        available,
                        "payment for {physical:?}"
                    );
                }
                assert!(receipt.payment.iter().any(|&amount| amount > 0));
                assert_eq!(view.players[player.index()].spells_cast_this_turn, 1);
                committed = true;
            }
            if committed
                && view.decision == "priority"
                && view.stack.is_empty()
                && view.resolving.is_none()
            {
                settled = true;
                break;
            }
            let other = game.observe(actor.other());
            assert!(other.actions.is_empty() && other.mana_payment.is_none());
            assert!(
                other.objects.iter().all(|o| o.zone != Zone::Hand
                    || o.owner == other.viewer
                    || other.known_hand.contains(&o.reference)),
                "{physical:?}"
            );
            continue_decision(&mut game, &view);
        }
        assert!(committed && settled, "{physical:?} did not finish");
        let expected = if id == 8613 {
            // Long Rest exiles itself after resolving, including with X equal to zero.
            Zone::Exile
        } else if physical.info().type_line.contains("Sorcery") || physical.is_instant() {
            Zone::Graveyard
        } else {
            Zone::Battlefield
        };
        for viewer in [player, player.other()] {
            let view = game.observe(viewer);
            let current = view.objects.iter().find(|o| o.id == card).unwrap();
            assert_eq!(
                (current.card, current.owner, current.zone),
                (physical, player, expected),
                "{physical:?}"
            );
            assert_ne!(current.reference, original);
        }
    }
}
