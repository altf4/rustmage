use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SpellKinds {
            kinds: 12,
            excluded: 0,
        }),
        &[Instruction::CounterSpellThenSearchItsController],
    ),
    ..CardRules::EMPTY
};
const SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(PlayerSet::Controller, 3)],
    ),
    ..CardRules::EMPTY
};
const UNCOUNTERABLE: CardRules = CardRules {
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..SPELL
};

fn counter(game: &mut Game, spell: CardId, target: CardId) {
    act(game, Action::Pass);
    cast(game, spell, Some(Target::Spell(target)));
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn the_search_uses_the_spells_controller_even_if_countering_is_impossible_and_draws_only_for_actual_hand_exiles()
 {
    let opt = Card::from_name("Opt").unwrap();
    let p = Player::P1;
    for uncounterable in [false, true] {
        let _rules = fixture_rules::activate(&[
            (opt, &SEARCH),
            (
                Card::Shock,
                if uncounterable {
                    &UNCOUNTERABLE
                } else {
                    &SPELL
                },
            ),
        ]);
        let mut game = scenario(p);
        let original = spawn(&mut game, p.other(), Card::Shock, Zone::Exile);
        let hand = spawn(&mut game, p, Card::Shock, Zone::Hand);
        let library = spawn(&mut game, p, Card::Shock, Zone::Library);
        let grave = spawn(&mut game, p, Card::Shock, Zone::Graveyard);
        let other_hand = spawn(&mut game, p.other(), Card::Shock, Zone::Hand);
        let different = spawn(&mut game, p, Card::Forest, Zone::Hand);
        let search = spawn(&mut game, p.other(), opt, Zone::Hand);
        game.grant_exile_play_permission(p, game.object_ref(original), false);
        act(&mut game, Action::AnnounceExile { card: original });
        pay(&mut game);
        counter(&mut game, search, original);
        assert_eq!(
            game.object_view(original).zone,
            if uncounterable {
                Zone::Stack
            } else {
                Zone::Graveyard
            }
        );
        assert!(game.observe(p).effect_choice.is_none());
        assert!(
            game.observe(p.other())
                .effect_choice
                .unwrap()
                .inspected_cards
                .is_some()
        );
        for invalid in [original, other_hand, different] {
            let object = game.object_ref(invalid);
            reject(&mut game, Action::SelectResolutionExile { object });
        }
        let saved = game.snapshot();
        for id in [hand, library, grave] {
            let object = game.object_ref(id);
            act(&mut game, Action::SelectResolutionExile { object });
        }
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == Action::FinishSearch)
            .unwrap();
        indexed
            .apply_index(p.other(), indexed.revision(), index)
            .unwrap();
        act(&mut game, Action::FinishSearch);
        assert_eq!(game.snapshot(), indexed.snapshot());
        settle(&mut game);
        for id in [hand, library, grave] {
            assert_eq!(game.object_view(id).zone, Zone::Exile);
        }
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(
            game.state.players[p.index()].life,
            if uncounterable { 23 } else { 20 }
        );
        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::FinishSearch);
        settle(&mut indexed);
        assert_eq!(indexed.state.players[p.index()].cards_drawn_this_turn, 0);
        assert_eq!(indexed.object_view(hand).zone, Zone::Hand);
    }
}

#[test]
fn the_adventure_name_is_captured_before_countering_and_the_physical_creature_in_graveyard_does_not_match()
 {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &SEARCH)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let original = put(&mut game, p, "Picklock Prankster", Zone::Hand);
    let similar = put(&mut game, p, "Picklock Prankster", Zone::Library);
    let search = spawn(&mut game, p.other(), opt, Zone::Hand);
    act(&mut game, Action::AnnounceAdventure { card: original });
    pay(&mut game);
    assert_eq!(game.object_view(original).name, "Free the Fae");
    counter(&mut game, search, original);
    assert_eq!(game.object_view(original).name, "Picklock Prankster");
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    for id in [original, similar] {
        let object = game.object_ref(id);
        reject(&mut game, Action::SelectResolutionExile { object });
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(game.object_view(similar).zone, Zone::Library);
}
