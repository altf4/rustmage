//! Shared Rivals prevention and post-assignment damage rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const COMBAT_PROTECTION: ReplacementSpec = ReplacementSpec::PreventCombatDamageToSelf;
const ALTISAUR: ReplacementSpec = ReplacementSpec::CapDamageToOtherControlledSubtype {
    subtype: "Dinosaur",
    maximum: 1,
};
const DOUBLE_TRAMPLE: ReplacementSpec = ReplacementSpec::DoubleSelfCombatDamageToPlayer;

const PROTECTED_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, COMBAT_PROTECTION)],
    }],
    extras: &CardExtras {
        replacement_effects: &[COMBAT_PROTECTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CAP_RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 8),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, ALTISAUR)],
    }],
    extras: &CardExtras {
        replacement_effects: &[ALTISAUR],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TRAMPLE_RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE_TRAMPLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE_TRAMPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn hit(
    game: &mut Game,
    source: CardId,
    target: Target,
    amount: i128,
    combat: bool,
    preventable: bool,
) {
    game.apply_damage_batch(&[DamageEvent {
        preventable,
        source: game.damage_source(source),
        target,
        amount,
        combat,
    }]);
    for _ in 0..8 {
        if game.state.replacements.is_none() || !game.advance_replacements(false) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::ChooseReplacement { .. } | Action::ChooseResolvedDamageReplacement { .. }
            )
        });
    }
    panic!("damage replacements did not finish");
}

#[test]
fn combat_prevention_ignores_other_or_unpreventable_damage() {
    let defender = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(defender, &PROTECTED_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let protected = spawn(&mut game, player, defender, Zone::Battlefield);
    let dealer = put(
        &mut game,
        player.other(),
        "Shivan Dragon",
        Zone::Battlefield,
    );
    let recipient = Target::Card(protected);

    hit(&mut game, dealer, recipient, 5, true, true);
    assert_eq!(game.object_view(protected).damage, 0);
    hit(&mut game, dealer, recipient, 3, false, true);
    assert_eq!(game.object_view(protected).damage, 3);
    hit(&mut game, dealer, recipient, 2, true, false);
    assert_eq!(game.object_view(protected).damage, 5);
}

#[test]
fn two_dinosaur_caps_keep_one_damage_per_source_and_exclude_each_self() {
    let defender = Card::from_name("Baloth Gorger").unwrap();
    let _rules = fixture_rules::activate(&[(defender, &CAP_RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = spawn(&mut game, player, defender, Zone::Battlefield);
    let second = spawn(&mut game, player, defender, Zone::Battlefield);
    let dinosaur = put(&mut game, player, "Thrashing Brontodon", Zone::Battlefield);
    let enemy_dinosaur = put(
        &mut game,
        player.other(),
        "Thrashing Brontodon",
        Zone::Battlefield,
    );
    let dealer = put(
        &mut game,
        player.other(),
        "Shivan Dragon",
        Zone::Battlefield,
    );
    let other_dealer = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);

    hit(&mut game, dealer, Target::Card(dinosaur), 3, false, true);
    assert_eq!(game.object_view(dinosaur).damage, 1);
    hit(
        &mut game,
        other_dealer,
        Target::Card(dinosaur),
        3,
        true,
        true,
    );
    assert_eq!(game.object_view(dinosaur).damage, 2);
    hit(
        &mut game,
        dealer,
        Target::Card(enemy_dinosaur),
        3,
        false,
        true,
    );
    assert_eq!(game.object_view(enemy_dinosaur).damage, 3);
    game.move_object(second, Zone::Graveyard);
    hit(&mut game, dealer, Target::Card(first), 3, false, true);
    assert_eq!(game.object_view(first).damage, 3);
}

#[test]
fn doubled_combat_damage_does_not_double_the_blockers_share() {
    let fixture = Card::from_name("Shivan Dragon").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &TRAMPLE_RULES)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let attacker = spawn(&mut game, player, fixture, Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    if game.state.pending == Pending::Damage {
        choose(&mut game, |action| {
            matches!(action, Action::AssignDamage { amount: 3, .. })
        });
    }
    assert_eq!(game.observe(player).players[opponent.index()].life, 18);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(attacker).damage, 3);
}

const PAIRED_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::DamageTargetAndTakeItsPowerDamage(15)],
    ),
    ..CardRules::EMPTY
};
const SIGNED_DESTRUCTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::DestroyTargetPlayersCreaturesRememberPower(0),
            Instruction::DamagePlayerByRememberedCreaturePower,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opposite_damage_in_one_event_uses_the_target_creatures_lifelink() {
    let player = Player::P0;
    let opponent = player.other();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &PAIRED_DAMAGE)]);
    let mut game = scenario(player);
    let fight = spawn(&mut game, player, spell, Zone::Hand);
    let target = put(
        &mut game,
        opponent,
        "Vampire of the Dire Moon",
        Zone::Battlefield,
    );
    cast(&mut game, fight, Some(Target::Card(target)));

    let mut illegal = game.clone();
    illegal.move_object(target, Zone::Exile);
    settle(&mut illegal);
    assert_eq!(illegal.state.players[player.index()].life, 20);
    assert_eq!(illegal.state.players[opponent.index()].life, 20);

    settle(&mut game);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 19);
    assert_eq!(game.state.players[opponent.index()].life, 21);
}

#[test]
fn damage_after_group_destruction_uses_signed_lki_and_live_survivors() {
    let player = Player::P0;
    let opponent = player.other();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SIGNED_DESTRUCTION)]);
    let mut game = scenario(player);
    let attack = spawn(&mut game, player, spell, Zone::Hand);
    let fallen = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let negative = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let survivor = put(
        &mut game,
        opponent,
        "Zetalpa, Primal Dawn",
        Zone::Battlefield,
    );
    let friendly = put(&mut game, player, "Shivan Dragon", Zone::Battlefield);
    game.state.objects[negative as usize].growth.power = -3;
    cast(&mut game, attack, Some(Target::Player(opponent)));
    settle(&mut game);

    assert_eq!(game.object_view(fallen).zone, Zone::Graveyard);
    assert_eq!(game.object_view(negative).zone, Zone::Graveyard);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    assert_eq!(game.object_view(friendly).zone, Zone::Battlefield);
    assert_eq!(game.state.players[opponent.index()].life, 14);
}

#[test]
fn damage_after_destruction_waits_for_the_linked_entry_choices() {
    let player = Player::P0;
    let opponent = player.other();
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &SIGNED_DESTRUCTION)]);
    let mut game = scenario(opponent);
    let survivor = put(
        &mut game,
        opponent,
        "Zetalpa, Primal Dawn",
        Zone::Battlefield,
    );
    let icon = put(&mut game, opponent, "Icon of Ancestry", Zone::Hand);
    cast(&mut game, icon, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::printed("Bird")),
        },
    );
    settle(&mut game);

    game.record_control(game.object_ref(icon), player, None);
    let deputy = put(&mut game, opponent, "Deputy of Detention", Zone::Hand);
    cast(&mut game, deputy, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(icon),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(icon).zone, Zone::Exile);
    assert_eq!(stats(&game, survivor).0, 4);

    let attack = spawn(&mut game, player, spell, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, attack, Some(Target::Player(opponent)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(deputy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 20);

    let dinosaur = Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::printed("Dinosaur")),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == dinosaur)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(opponent, game.revision(), index)
        .unwrap();
    act(&mut game, dinosaur);
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(icon).controller, opponent);
    assert_eq!(game.object_view(survivor).zone, Zone::Battlefield);
    assert_eq!(stats(&game, survivor).0, 5);
    assert_eq!(game.state.players[opponent.index()].life, 14);
}
