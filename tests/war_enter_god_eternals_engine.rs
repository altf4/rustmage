//! The shared actual-damage receipt and distinct target roles used by Enter the God-Eternals.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const SOURCE: &str = "Divination";
const ENTER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[
            Instruction::DamageRememberCreatures(4),
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::DamageDealtThisWay),
            Instruction::SelectGroup(1),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
const PREVENT: ReplacementSpec = ReplacementSpec::PreventOpposingDamageToControllerOrPermanent(2);
const PREVENT_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
}];
const PREVENTER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: PREVENT_GROUPS,
    extras: &CardExtras {
        static_ability_groups: PREVENT_GROUPS,
        replacement_effects: &[PREVENT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
const REDIRECT_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
}];
const REDIRECTOR: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    static_groups: REDIRECT_GROUPS,
    extras: &CardExtras {
        static_ability_groups: REDIRECT_GROUPS,
        replacement_effects: &[REDIRECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PROTECT_PLAYER: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::PlayerHexproofThisTurn]),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn enter_gains_from_the_settled_amount_after_damage_modification_and_prevention() {
    let _rules = fixture_rules::activate(&[
        (named(SOURCE), &ENTER),
        (named("Grizzly Bears"), &PREVENTER),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut initial = scenario(player);
    let victim = put(&mut initial, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut initial, player, SOURCE, Zone::Hand);
    let library = initial.state.players[opponent.index()].library.len();
    let targets = [Target::Card(victim), Target::Player(opponent)];

    for shielded in [false, true] {
        let mut game = initial.clone();
        if shielded {
            game.add_counter(victim, CounterKind::Shield, 1);
        }
        announce(&mut game, spell, &targets);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            if shielded { 20 } else { 24 }
        );
        assert_eq!(game.counter_count(victim, CounterKind::Shield), 0);
        assert_eq!(
            game.object_view(victim).zone,
            if shielded {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            game.state.players[opponent.index()].library.len(),
            library - 4
        );
    }

    let prevention = put(&mut initial, opponent, "Grizzly Bears", Zone::Battlefield);
    let doubler = put(&mut initial, player, "Twinflame Tyrant", Zone::Battlefield);
    announce(&mut initial, spell, &targets);
    pass_pair(&mut initial);
    assert_eq!(initial.actor(), Some(opponent));
    assert_eq!(
        initial
            .observe(opponent)
            .replacement_choice
            .unwrap()
            .damage
            .unwrap()
            .amount,
        4
    );
    let double = Action::ChooseReplacement {
        source: initial.object_ref(doubler),
        ability: 0,
    };
    let prevent = Action::ChooseReplacement {
        source: initial.object_ref(prevention),
        ability: 0,
    };
    let mut indexed = initial.clone();
    let index = initial
        .legal_actions()
        .iter()
        .position(|a| *a == double)
        .unwrap();
    indexed
        .apply_index(opponent, initial.revision(), index)
        .unwrap();
    let mut double_first = initial.clone();
    act(&mut double_first, double);
    settle(&mut double_first);
    settle(&mut indexed);
    assert_eq!(double_first.snapshot(), indexed.snapshot());
    assert_eq!(double_first.state.players[player.index()].life, 26);
    act(&mut initial, prevent);
    settle(&mut initial);
    assert_eq!(initial.state.players[player.index()].life, 24);
    for branch in [initial, double_first] {
        assert_eq!(
            branch.state.players[opponent.index()].library.len(),
            library - 4
        );
        assert_eq!(branch.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn enter_counts_the_damage_dealt_by_its_event_after_redirection() {
    let _rules =
        fixture_rules::activate(&[(named(SOURCE), &ENTER), (named("Hill Giant"), &REDIRECTOR)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let victim = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let receiver = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, SOURCE, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(victim), Target::Player(player)],
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(game.object_view(victim).damage, 0);
    assert_eq!(game.object_view(receiver).damage, 4);
    assert_eq!(game.state.players[player.index()].library.len(), 4);
    assert_eq!(game.state.players[opponent.index()].library.len(), 8);
}

#[test]
fn enter_constrains_both_announcements_and_only_skips_the_illegal_roles_at_resolution() {
    let _rules =
        fixture_rules::activate(&[(named(SOURCE), &ENTER), (named("Opt"), &PROTECT_PLAYER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut initial = scenario(player);
    let victim = put(&mut initial, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut initial, player, SOURCE, Zone::Hand);
    let protection = put(&mut initial, opponent, "Opt", Zone::Hand);
    let target = |target| Action::ChooseTarget { target };
    act(&mut initial, Action::AnnounceCast { card: spell });
    reject(&mut initial, Action::FinishTargets);
    reject(&mut initial, target(Target::Player(opponent)));
    act(&mut initial, target(Target::Card(victim)));
    reject(&mut initial, Action::FinishTargets);
    reject(&mut initial, target(Target::Card(victim)));
    act(&mut initial, target(Target::Player(opponent)));
    pay(&mut initial);

    for (creature_legal, player_legal) in [(false, true), (true, false), (false, false)] {
        let mut game = initial.clone();
        if !creature_legal {
            game.move_object(victim, Zone::Exile);
        }
        if !player_legal {
            act(&mut game, Action::Pass);
            cast(&mut game, protection, None);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[player.index()].life,
            if creature_legal { 24 } else { 20 }
        );
        assert_eq!(
            game.state.players[opponent.index()].library.len(),
            if player_legal { 4 } else { 8 }
        );
        assert_eq!(
            game.object_view(victim).zone,
            if creature_legal {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
    }
}
