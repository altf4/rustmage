//! Mana replacements, chosen-color quantities and projected payments.
use crate::support::*;
use crate::thb::branch;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const TWO_GREEN: Mana = [0, 0, 0, 0, 2, 0];
const TAP: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    cycling: false,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};
const LOTUS: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Devotion)],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const MULTIPLIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledTapManaMultiplier(3)],
    }],
    ..CardRules::EMPTY
};
const BONUS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledLandTapManaBonus(GREEN)],
    }],
    ..CardRules::EMPTY
};
const GOLD: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::any_color(1))],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const UNTAPPED: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::SourceUntapped,
    stats: Stats {
        power: 2,
        toughness: 0,
    },
};
const PLANT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(0, UNTAPPED)],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[UNTAPPED],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(
            ManaProduction::TapChoiceAtCreaturePowerThreshold {
                colors: 31,
                power: 4,
                below: 1,
                at_least: 2,
            },
        )],
        ..TAP
    }],
    ..CardRules::EMPTY
};
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn tap(card: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    }
}
#[test]
fn one_color_at_its_own_devotion_including_zero_and_funded_choices() {
    let lotus = named("Soul-Guide Lantern");
    let ancient = named("Swiftfoot Boots");
    let _scope = fixture_rules::activate(&[(lotus, &LOTUS), (ancient, &MULTIPLIER)]);
    let mut g = scenario(P);
    let source = spawn(&mut g, P, lotus, Zone::Battlefield);
    put(&mut g, P, "Dryad Militant", Zone::Battlefield);
    put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    put(&mut g, P.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.players[P.index()].mana = [0; 6];
    let spell = put(&mut g, P, "Colossal Dreadmaw", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(source, GREEN));
    reject(&mut g, tap(source, [2, 0, 0, 0, 0, 0]));
    let mut zero = g.clone();
    branch(&mut zero, tap(source, [0; 6]));
    assert!(zero.object_view(source).tapped);
    assert_eq!(zero.state.players[P.index()].mana, [0; 6]);
    let mut white = g.clone();
    branch(&mut white, tap(source, [1, 0, 0, 0, 0, 0]));
    assert_eq!(white.state.players[P.index()].mana, [1, 0, 0, 0, 0, 0]);
    spawn(&mut g, P, ancient, Zone::Battlefield);
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(source, [1, 0, 0, 0, 0, 0]));
    branch(&mut g, tap(source, TWO_GREEN));
    assert_eq!(g.state.players[P.index()].mana, [0, 0, 0, 0, 6, 0]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn threshold_sees_tapped_power_and_never_splits_colors() {
    let _scope = fixture_rules::activate(&[(Card::GrizzlyBears, &PLANT)]);
    let mut g = scenario(P);
    g.state.players[P.index()].mana = [0; 6];
    let source = spawn(&mut g, P, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut g, P, Card::GrizzlyBears, Zone::Hand);
    assert_eq!(g.stats(source).power, 4);
    reject(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(source, TWO_GREEN));
    assert!(g.legal_actions().contains(&tap(source, GREEN)));
    put(&mut g, P, "Colossal Dreadmaw", Zone::Battlefield);
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(source, [1, 0, 0, 0, 1, 0]));
    branch(&mut g, tap(source, TWO_GREEN));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
}

#[test]
fn stacked_replacements_multiply_only_the_base_mana_from_an_actual_tap() {
    let ancient = named("Swiftfoot Boots");
    let bonus = named("Soul-Guide Lantern");
    let gold = named("A Realm Reborn");
    let _scope = fixture_rules::activate(&[(ancient, &MULTIPLIER), (bonus, &BONUS), (gold, &GOLD)]);
    let mut g = scenario(P);
    g.state.players[P.index()].mana = [0; 6];
    spawn(&mut g, P, ancient, Zone::Battlefield);
    spawn(&mut g, P, ancient, Zone::Battlefield);
    spawn(&mut g, P.other(), ancient, Zone::Battlefield);
    spawn(&mut g, P, bonus, Zone::Battlefield);
    let treasure = spawn(&mut g, P, gold, Zone::Battlefield);
    g.state.objects[treasure as usize].tapped = true;
    let land = put(&mut g, P, "Lush Portico", Zone::Battlefield);
    branch(&mut g, tap(treasure, GREEN));
    assert_eq!(g.state.players[P.index()].mana, GREEN);
    branch(&mut g, Action::TapMana { card: land });
    assert_eq!(g.state.players[P.index()].mana, [9, 0, 0, 0, 2, 0]);
}
