use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const JAYA: ReplacementSpec = ReplacementSpec::OtherControlledColorDamagePlus {
    color: ChoiceColor::Red,
    amount: 1,
};
const WANDERER: ReplacementSpec = ReplacementSpec::PreventNoncombatDamageToYouOrOtherPermanent;
const GIDEON: ReplacementSpec = ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn;

const fn provider(extras: &'static CardExtras, groups: &'static [StaticAbilityGroup]) -> CardRules {
    CardRules {
        effect: Effect::Creature(2, 5),
        static_groups: groups,
        extras,
        ..CardRules::EMPTY
    }
}
const JAYA_EXTRAS: CardExtras = CardExtras {
    replacement_effects: &[JAYA],
    ..CardExtras::EMPTY
};
const JAYA_RULES: CardRules = provider(
    &JAYA_EXTRAS,
    &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, JAYA)],
    }],
);
const WANDERER_EXTRAS: CardExtras = CardExtras {
    replacement_effects: &[WANDERER],
    ..CardExtras::EMPTY
};
const WANDERER_RULES: CardRules = provider(
    &WANDERER_EXTRAS,
    &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, WANDERER)],
    }],
);
const GIDEON_EXTRAS: CardExtras = CardExtras {
    replacement_effects: &[GIDEON],
    ..CardExtras::EMPTY
};
const GIDEON_RULES: CardRules = provider(
    &GIDEON_EXTRAS,
    &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, GIDEON)],
    }],
);

fn hit(game: &mut Game, source: CardId, target: Target, combat: bool, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        preventable,
        source: game.damage_source(source),
        target,
        amount: 1,
        combat,
    }]);
    if game.state.replacements.is_some() {
        assert!(!game.advance_replacements(false));
    }
}

#[test]
fn only_another_controlled_red_source_gets_the_bonus_against_any_recipient() {
    let fixture = Card::from_name("Goblin Smuggler").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &JAYA_RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = spawn(&mut game, player, fixture, Zone::Battlefield);
        let red = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        let green = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let foe = put(
            &mut game,
            player.other(),
            "Shivan Dragon",
            Zone::Battlefield,
        );
        let cases = [
            (provider, Target::Player(player.other()), false, 1),
            (red, Target::Player(player.other()), true, 2),
            (red, Target::Card(green), false, 2),
            (red, Target::Player(player), false, 2),
            (foe, Target::Player(player), false, 1),
            (green, Target::Player(player.other()), false, 1),
        ];
        for (source, recipient, combat, expected) in cases {
            let mut branch = game.clone();
            hit(&mut branch, source, recipient, combat, true);
            match recipient {
                Target::Player(p) => {
                    assert_eq!(branch.state.players[p.index()].life, 20 - expected)
                }
                Target::Card(id) => assert_eq!(branch.object_view(id).damage, expected),
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn noncombat_prevention_covers_the_controller_and_other_permanents() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WANDERER_RULES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let provider = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let own = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        let foe = put(
            &mut game,
            player.other(),
            "Shivan Dragon",
            Zone::Battlefield,
        );
        hit(&mut game, foe, Target::Player(player), false, true);
        hit(&mut game, foe, Target::Card(own), false, true);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.object_view(own).damage, 0);
        hit(&mut game, foe, Target::Card(provider), false, true);
        hit(&mut game, own, Target::Card(foe), false, true);
        hit(&mut game, foe, Target::Card(own), true, true);
        assert_eq!(game.object_view(provider).damage, 1);
        assert_eq!(game.object_view(foe).damage, 1);
        assert_eq!(game.object_view(own).damage, 1);
        hit(&mut game, foe, Target::Player(player), false, false);
        assert_eq!(game.state.players[player.index()].life, 19);
    }
}

#[test]
fn self_prevention_only_applies_during_its_current_controllers_turn() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GIDEON_RULES)]);
    let mut game = scenario(Player::P0);
    let provider = spawn(&mut game, Player::P0, Card::GrizzlyBears, Zone::Battlefield);
    let foe = put(&mut game, Player::P1, "Shivan Dragon", Zone::Battlefield);
    hit(&mut game, foe, Target::Card(provider), true, true);
    assert_eq!(game.object_view(provider).damage, 0);
    game.record_control(game.object_ref(provider), Player::P1, None);
    game.refresh_controllers();
    hit(&mut game, foe, Target::Card(provider), false, true);
    assert_eq!(game.object_view(provider).damage, 1);
    game.state.active = Player::P1;
    hit(&mut game, foe, Target::Card(provider), false, true);
    assert_eq!(game.object_view(provider).damage, 1);
}

const DOVIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::PreventDamageFromAndToTargetsUntilNextTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_bidirectional_prevention_expires_when_its_granting_player_next_starts_a_turn() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DOVIN)]);
    for player in [Player::P0, Player::P1] {
        let foe = player.other();
        let mut game = scenario(player);
        let creature = put(&mut game, foe, "Shivan Dragon", Zone::Battlefield);
        let peer = put(&mut game, foe, "Shivan Dragon", Zone::Battlefield);
        let source = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, source, Some(Target::Card(creature)));
        settle(&mut game);
        let mut reincarnated = game.clone();
        reincarnated.move_object(creature, Zone::Exile);
        reincarnated.move_object(creature, Zone::Battlefield);
        hit(
            &mut reincarnated,
            creature,
            Target::Player(player),
            false,
            true,
        );
        assert_eq!(reincarnated.state.players[player.index()].life, 19);

        hit(&mut game, creature, Target::Player(player), false, true);
        hit(&mut game, peer, Target::Card(creature), false, true);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.object_view(creature).damage, 0);
        hit(&mut game, creature, Target::Player(player), false, false);
        assert_eq!(game.state.players[player.index()].life, 19);

        for active in [foe, player] {
            game.state.step = Step::End;
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.state.active, active);
            hit(&mut game, creature, Target::Player(player), true, true);
            assert_eq!(
                game.state.players[player.index()].life,
                if active == foe { 19 } else { 18 }
            );
        }
    }
}

const HUATLI: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCombatDamageByToughness],
    }],
    ..CardRules::EMPTY
};

#[test]
fn toughness_assignment_applies_even_when_the_attackers_power_is_greater() {
    let fixture = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &HUATLI)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, fixture, Zone::Battlefield);
        let attacker = put(&mut game, player, "Ball Lightning", Zone::Battlefield);
        assert_eq!(stats(&game, attacker), (6, 1));
        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        let mut without = game.clone();
        without.move_object(source, Zone::Graveyard);
        for (mut game, expected) in [(game, 19), (without, 14)] {
            act(&mut game, Action::Attack { card: attacker });
            act(&mut game, Action::FinishAttackers);
            for _ in 0..12 {
                if game.state.players[player.other().index()].life != 20 {
                    break;
                }
                if matches!(game.state.pending, Pending::Blockers) {
                    act(&mut game, Action::FinishBlockers);
                } else {
                    act(&mut game, Action::Pass);
                }
            }
            assert_eq!(game.state.players[player.other().index()].life, expected);
        }
    }
}

const SACRIFICE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::RememberPermanents {
                    require_battlefield_source: false,
                },
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    source_only: false,
                    kinds: 1 | PLANESWALKER_KIND as u8,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                    keywords: Keywords::NONE,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::RedirectPlayerAndControlledPermanentDamageToRememberedThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn simultaneous_damage_is_redirected_to_one_chosen_creature_for_each_whole_batch() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SACRIFICE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(
            &mut game,
            player.other(),
            "Shivan Dragon",
            Zone::Battlefield,
        );
        let first = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        let second = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
        for choice in [first, second] {
            let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
            cast(&mut game, spell, None);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            let object = game.object_ref(choice);
            act(&mut game, Action::ChooseEffectObject { object });
        }
        let events = [
            Target::Card(first),
            Target::Player(player),
            Target::Card(second),
        ]
        .map(|target| DamageEvent {
            preventable: false,
            source: game.damage_source(source),
            target,
            amount: 1,
            combat: false,
        });
        game.apply_damage_batch(&events);
        assert!(game.advance_replacements(false));
        let before = game.snapshot();
        let choices: Vec<_> = game
            .legal_actions()
            .into_iter()
            .filter(|action| matches!(action, Action::ChooseResolvedDamageReplacement { .. }))
            .collect();
        assert_eq!(choices.len(), 2);
        for (chosen, action) in [first, second].into_iter().zip(choices) {
            let other = if chosen == first { second } else { first };
            let mut branch = game.clone();
            let mut indexed = game.clone();
            let index = game
                .legal_actions()
                .iter()
                .position(|entry| entry == &action)
                .unwrap();
            indexed
                .apply_index(player, indexed.revision(), index)
                .unwrap();
            act(&mut branch, action);
            assert_eq!(indexed.snapshot(), branch.snapshot());
            assert_eq!(branch.actor(), Some(player));
            assert_eq!(branch.object_view(chosen).damage, 3);
            assert_eq!(branch.object_view(other).damage, 0);
            assert_eq!(branch.state.players[player.index()].life, 20);
            indexed.restore(&before).unwrap();
            assert_eq!(indexed.snapshot(), before);
        }
        let selected = choose_redirection(&game);
        act(&mut game, selected);
        game.state.step = Step::End;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        hit(&mut game, source, Target::Player(player), true, false);
        assert_eq!(game.state.players[player.index()].life, 19);
    }
}

fn choose_redirection(game: &Game) -> Action {
    game.legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::ChooseResolvedDamageReplacement { .. }))
        .unwrap()
}
