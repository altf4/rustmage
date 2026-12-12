use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const CONDITIONAL_DAMAGE: AmountValue = AmountValue::Sum(&[
    AmountValue::Fixed(1),
    AmountValue::Multiple {
        value: &AmountValue::TargetNoncombatDamagedThisTurn(0),
        factor: 2,
    },
]);
const DAMAGE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::RememberCount(CONDITIONAL_DAMAGE),
            Instruction::DamageScaled(AmountValue::RememberedCount),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::RememberedCount),
        ],
    ),
    ..CardRules::EMPTY
};

const PREVENT_AND_MILL: ReplacementSpec =
    ReplacementSpec::PreventControllerDamageAndMill { factor: 2 };
const PREVENTING_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, PREVENT_AND_MILL)],
    }],
    extras: &CardExtras {
        replacement_effects: &[PREVENT_AND_MILL],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn deal_prior_damage(game: &mut Game, from: CardId, to: CardId, combat: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(from),
        target: Target::Card(to),
        amount: 1,
        combat,
        preventable: true,
    }]);
    game.advance_replacements(true);
}

#[test]
fn damage_history_counts_only_actual_noncombat_damage_to_the_same_incarnation() {
    let spell = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &DAMAGE_SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let dealer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let finisher = spawn(&mut game, player, spell, Zone::Hand);
    game.add_counter(recipient, CounterKind::PlusOne, 4);
    deal_prior_damage(&mut game, dealer, recipient, true);

    let mut prevented = game.clone();
    prevented.add_counter(recipient, CounterKind::Shield, 1);
    deal_prior_damage(&mut prevented, dealer, recipient, false);
    assert_eq!(prevented.counter_count(recipient, CounterKind::Shield), 0);
    assert_eq!(prevented.object_view(recipient).damage, 1);

    let mut hurt = game.clone();
    deal_prior_damage(&mut hurt, dealer, recipient, false);
    assert_eq!(hurt.object_view(recipient).damage, 2);
    assert_eq!(hurt.observe(player).permanent_damage_history.len(), 1);
    assert_eq!(hurt.observe(player).permanent_damage_history[0].amount, 2);
    let mut blinked = hurt.clone();
    let old_recipient = blinked.object_ref(recipient);
    blinked.move_object(recipient, Zone::Exile);
    blinked.move_object(recipient, Zone::Battlefield);
    assert_ne!(old_recipient, blinked.object_ref(recipient));

    for (mut branch, expected_damage, expected_life) in [
        (game, 2, 21),
        (prevented, 2, 21),
        (hurt, 5, 23),
        (blinked, 1, 21),
    ] {
        cast(&mut branch, finisher, Some(Target::Card(recipient)));
        settle(&mut branch);
        assert_eq!(branch.object_view(recipient).damage, expected_damage);
        assert_eq!(branch.state.players[player.index()].life, expected_life);
    }
}

#[test]
fn damage_to_the_protected_player_mills_twice_even_when_it_is_unpreventable() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PREVENTING_CREATURE)]);
    for attacker in [Player::P0, Player::P1] {
        let defender = attacker.other();
        for unpreventable in [false, true] {
            let mut game = scenario(attacker);
            put(&mut game, defender, "Hill Giant", Zone::Battlefield);
            if unpreventable {
                put(&mut game, attacker, "Sunspine Lynx", Zone::Battlefield);
            }
            let shock = put(&mut game, attacker, "Shock", Zone::Hand);
            cast(&mut game, shock, Some(Target::Player(defender)));
            settle(&mut game);
            assert_eq!(game.library_card_count(defender), 4);
            assert_eq!(game.library_card_count(attacker), 8);
            assert_eq!(
                game.state.players[defender.index()].life,
                if unpreventable { 18 } else { 20 }
            );
        }
    }
}

#[test]
fn the_affected_player_chooses_damage_prevention_order_through_restore() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &PREVENTING_CREATURE)]);
    let attacker = Player::P0;
    let defender = attacker.other();
    let mut game = scenario(attacker);
    let angel = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let mindskinner = put(&mut game, attacker, "The Mindskinner", Zone::Battlefield);
    let shock = put(&mut game, attacker, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(defender)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(defender));
    let choose = |source: CardId| Action::ChooseReplacement {
        source: game.object_ref(source),
        ability: 0,
    };
    let angel_first = choose(angel);
    let mindskinner_first = choose(mindskinner);
    let snapshot = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == angel_first)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(defender, game.revision(), index)
        .unwrap();
    act(&mut game, angel_first);
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.library_card_count(defender), 4);
    assert_eq!(game.state.players[defender.index()].life, 20);

    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, mindskinner_first);
    settle(&mut indexed);
    assert_eq!(indexed.library_card_count(defender), 6);
    assert_eq!(indexed.state.players[defender.index()].life, 20);
}
