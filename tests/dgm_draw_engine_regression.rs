use crate::{passes, support::*};
use rustmage_core::engine::*;

#[test]
fn first_draw_step_child_unlocks_the_second_doubler() {
    let player = Player::P0;
    let mut game = scenario(player);
    for card in ["Mr. Spock, Science Officer", "Teferi's Ageless Insight"] {
        put(&mut game, player, card, Zone::Battlefield);
    }
    game.begin_step(Step::Upkeep);
    passes(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    // Spock replaces the turn draw with two. Only the first is exempt
    // from Insight. The second draws twice, without reapplying Spock.
    assert_eq!(game.hand_count(player), 3);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}

#[test]
fn first_draw_step_success_keeps_both_later_redirected_draw_choices() {
    use crate::forks::branch;
    use rustmage_core::{cards::authored::CardRules, cards::*};

    const REDIRECT: CardRules = CardRules {
        effect: Effect::Creature(3, 1),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ReplaceOpponentDrawExceptFirstWithOwnDraw],
        }],
        ..CardRules::EMPTY
    };
    const EMPTY_HAND: CardRules = CardRules {
        effect: Effect::Creature(2, 1),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDrawAndLoseOneLifeWithEmptyHand],
        }],
        ..CardRules::EMPTY
    };
    const THREE: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(3)]),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &REDIRECT),
        (Card::from_name("Bear Cub").unwrap(), &EMPTY_HAND),
        (Card::from_name("Opt").unwrap(), &THREE),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    for player in [p, q] {
        for id in game.state.players[player.index()].library.clone() {
            game.move_object(id, Zone::Exile);
        }
    }
    let last = put(&mut game, p, "Mountain", Zone::Library);
    let replaced = put(&mut game, p, "Island", Zone::Library);
    let thief = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let scrivener = put(&mut game, q, "Bear Cub", Zone::Battlefield);
    let skip = put(&mut game, q, "Living Conundrum", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.replace_next_draw_with_top_exile_play(p, game.object_ref(thief));
    passes(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.object_view(replaced).zone, Zone::Exile);
    assert!(!game.state.players[p.index()].drew_in_own_draw_step);

    game.state.players[p.index()].mana = [8; 6];
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    assert_eq!(game.object_view(last).zone, Zone::Hand);
    let source = game.object_ref(scrivener);
    for life in [20, 19] {
        assert_eq!(game.state.players[q.index()].life, life);
        let order = game
            .observe(q)
            .draw_replacement
            .expect("another redirected draw");
        assert_eq!(order.player, q);
        assert_eq!(order.empty_hand_sources, [source]);
        assert_eq!(order.skip_empty_sources, [game.object_ref(skip)]);
        branch(&mut game, Action::ChooseEmptyHandDrawReplacement { source });
    }
    assert_eq!(game.state.players[q.index()].life, 18);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[q.index()].cards_drawn_this_turn, 0);
    assert!(game.state.players.iter().all(|s| !s.attempted_empty_draw));
    assert_eq!(game.state.pending, Pending::Priority);
}
