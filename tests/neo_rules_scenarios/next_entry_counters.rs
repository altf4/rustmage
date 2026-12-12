//! Storyweave freezes a public, controller-specific replacement for one simultaneous entry.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BONUS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::NextEnchantmentCreatureEntryCounters(2)],
    ),
    ..CardRules::EMPTY
};

fn grant(game: &mut Game, player: Player) {
    let spell = put(game, player, "Shock", Zone::Hand);
    cast(game, spell, None);
    settle(game);
}
fn amount(game: &Game, player: Player) -> u64 {
    game.observe(player.other()).players[player.index()].next_enchantment_creature_entry_counters
}

#[test]
fn next_batch_boosts_each_matching_token_with_normal_counter_replacements() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BONUS)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        grant(&mut game, player);
        grant(&mut game, player);
        assert_eq!(amount(&game, player), 4);
        let other_spell = put(&mut game, player, "Bear Cub", Zone::Hand);
        cast(&mut game, other_spell, None);
        settle(&mut game);
        assert_eq!(game.counter_count(other_spell, CounterKind::PlusOne), 0);

        let opposing_spell = put(&mut game, player.other(), "Glimmerburst", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, opposing_spell, None);
        settle(&mut game);
        assert_eq!(amount(&game, player), 4);
        let opposing = game.controlled_token_ids(player.other()).next().unwrap();
        assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 0);

        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        let spell = put(&mut game, player, "Glimmerburst", Zone::Hand);
        cast(&mut game, spell, None);
        let checkpoint = game.snapshot();
        act(&mut game, Action::Pass);
        let mut indexed = game.clone();
        let actor = indexed.actor().unwrap();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        indexed
            .apply_index(actor, indexed.revision(), index)
            .unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(indexed.snapshot(), game.snapshot());
        settle(&mut game);
        let glimmers: Vec<_> = game.controlled_token_ids(player).collect();
        assert_eq!(glimmers.len(), 2);
        assert!(
            glimmers
                .iter()
                .all(|&card| game.counter_count(card, CounterKind::PlusOne) == 8)
        );
        assert_eq!(amount(&game, player), 0);

        let next = put(&mut game, player, "Enduring Vitality", Zone::Hand);
        cast(&mut game, next, None);
        settle(&mut game);
        assert_eq!(game.counter_count(next, CounterKind::PlusOne), 0);
        game.restore(&checkpoint).unwrap();
        assert_eq!(amount(&game, player), 4);
        assert_eq!(game.controlled_token_ids(player).count(), 0);
    }
}

#[test]
fn redirected_entries_and_enchantment_only_returns_preserve_the_grant_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BONUS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    grant(&mut game, player);
    let spirit = put(&mut game, player, "Enduring Vitality", Zone::Graveyard);
    let redirected = game.entry_move(spirit, Zone::Battlefield, false);
    zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE
        .with(|rule| rule.set(Some(game.object_ref(spirit))));
    game.stage_entries(vec![redirected], None);
    zone_replacements::TEST_REDIRECT_ENTRY_TO_EXILE.with(|rule| rule.set(None));
    assert_eq!(game.object_view(spirit).zone, Zone::Exile);
    assert_eq!(amount(&game, player), 2);

    let mut enchantment = game.entry_move(spirit, Zone::Battlefield, false);
    enchantment.enchantment_return = true;
    game.stage_entries(vec![enchantment], None);
    assert_eq!(game.object_view(spirit).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(spirit, CounterKind::PlusOne), 0);
    assert_eq!(amount(&game, player), 2);
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(amount(&game, player), 0);
}
