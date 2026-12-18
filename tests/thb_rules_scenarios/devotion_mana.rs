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

const ALTAR: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[
            Instruction::AddMana(ManaProduction::any_color(1)),
            Instruction::GainLifeIfControlsAny {
                amount: 1,
                filters: &[
                    ControlledPermanentFilter {
                        subtype: Some("God"),
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        subtype: Some("Demigod"),
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        legendary: true,
                        all_kinds: 32,
                        ..ControlledPermanentFilter::ANY
                    },
                ],
            },
        ],
        ..TAP
    }],
    ..CardRules::EMPTY
};
const GUARDED: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
        guard: ActivationGuard::LifeAboveStarting(1),
        ..TAP
    }],
    ..CardRules::EMPTY
};
const DOUBLE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LifeGainDouble],
    }],
    ..CardRules::EMPTY
};
const BLANK: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    ..CardRules::EMPTY
};

#[test]
fn conditional_gain_unlocks_another_producer_and_is_retained_only_with_its_source() {
    let altar = named("Soul-Guide Lantern");
    let other = named("Swiftfoot Boots");
    let legend = named("Shigeki, Jukai Visionary");
    let _scope = fixture_rules::activate(&[(altar, &ALTAR), (other, &GUARDED), (legend, &BLANK)]);
    let mut g = scenario(P);
    let first = spawn(&mut g, P, altar, Zone::Battlefield);
    let second = spawn(&mut g, P, other, Zone::Battlefield);
    spawn(&mut g, P.other(), legend, Zone::Battlefield);
    let spell = put(&mut g, P, "Grizzly Bears", Zone::Hand);
    g.state.players[P.index()].mana = [0; 6];
    reject(&mut g, Action::AnnounceCast { card: spell });
    let mut alone = g.clone();
    branch(&mut alone, tap(first, GREEN));
    assert_eq!(alone.state.players[P.index()].life, 20);
    spawn(&mut g, P, legend, Zone::Battlefield);
    let mut prevented = g.clone();
    prevented.state.players[P.index()].cannot_gain_life_until_cleanup = true;
    reject(&mut prevented, Action::AnnounceCast { card: spell });
    g.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
        g.state.clone(),
        P,
        spell,
    )));
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(second, GREEN));
    branch(&mut g, tap(first, GREEN));
    assert_eq!(g.state.players[P.index()].life, 21);
    let mut rollback = g.clone();
    branch(&mut g, tap(second, GREEN));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    rollback.finish_cast_rollback(false);
    for keep in [false, true] {
        let mut child = rollback.clone();
        branch(&mut child, Action::ChooseManaRollback { keep });
        assert_eq!(child.state.players[P.index()].life, 20 + i128::from(keep));
        assert_eq!(
            child.state.players[P.index()].life_gain_events_this_turn,
            u64::from(keep)
        );
        assert_eq!(child.object_view(first).tapped, keep);
        assert_eq!(
            child.state.players[P.index()].mana,
            if keep { GREEN } else { [0; 6] }
        );
        assert_eq!(child.object_view(spell).zone, Zone::Hand);
    }
}

#[test]
fn mana_gain_is_one_replaceable_event_and_the_decision_is_private() {
    let altar = named("Soul-Guide Lantern");
    let other = named("Swiftfoot Boots");
    let legend = named("Shigeki, Jukai Visionary");
    let _scope = fixture_rules::activate(&[(altar, &ALTAR), (other, &DOUBLE), (legend, &BLANK)]);
    let mut g = scenario(P);
    let first = spawn(&mut g, P, altar, Zone::Battlefield);
    let double = spawn(&mut g, P, other, Zone::Battlefield);
    let add = put(&mut g, P, "Angel of Vitality", Zone::Battlefield);
    spawn(&mut g, P, legend, Zone::Battlefield);
    put(
        &mut g,
        P,
        "Go-Shintai of Boundless Vigor",
        Zone::Battlefield,
    );
    g.state.players[P.index()].mana = [0; 6];
    branch(&mut g, tap(first, GREEN));
    assert_eq!(g.state.pending, Pending::LifeGainReplacement { player: P });
    assert!(g.observe(P.other()).life_gain_replacement_choice.is_none());
    for (source, expected) in [(add, 24), (double, 23)] {
        let mut child = g.clone();
        let choice=child.legal_actions().into_iter().find(|action|
            matches!(action,Action::ChooseReplacement{source:object,..} if object.card==source)).unwrap();
        branch(&mut child, choice);
        assert_eq!(child.state.players[P.index()].life, expected);
        assert_eq!(child.state.players[P.index()].life_gain_events_this_turn, 1);
        assert_eq!(child.state.players[P.index()].mana, GREEN);
    }
}

#[test]
fn sacrificing_a_colored_source_before_tapping_lotus_can_strand_the_announced_spell() {
    const OFFERING: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
            ..TAP
        }],
        ..CardRules::EMPTY
    };
    let lotus = named("Soul-Guide Lantern");
    let _scope = fixture_rules::activate(&[(lotus, &LOTUS), (Card::GrizzlyBears, &OFFERING)]);
    let mut g = scenario(P);
    let producer = spawn(&mut g, P, lotus, Zone::Battlefield);
    let victim = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut g, P, "Bear Cub", Zone::Battlefield);
    }
    let spell = put(&mut g, P, "Colossal Dreadmaw", Zone::Hand);
    g.state.players[P.index()].mana = [0; 6];
    let mut short = g.clone();
    branch(&mut short, tap(victim, GREEN));
    reject(&mut short, Action::AnnounceCast { card: spell });
    branch(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, tap(victim, GREEN));
    branch(&mut g, tap(producer, [0, 0, 0, 0, 5, 0]));
    branch(&mut g, tap(victim, GREEN));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
}

#[test]
fn only_replacement_orders_which_fund_a_locked_payment_are_available() {
    const THRESHOLD: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            guard: ActivationGuard::LifeAboveStarting(4),
            program: &[Instruction::AddMana(ManaProduction::Fixed(GREEN))],
            ..TAP
        }],
        ..CardRules::EMPTY
    };
    const TAX: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CounterOpponentsUnlessPayEach(4)],
        ),
        ..CardRules::EMPTY
    };
    let altar = named("Soul-Guide Lantern");
    let threshold = named("Short Bow");
    let legend = named("Shigeki, Jukai Visionary");
    let other = named("Swiftfoot Boots");
    let _scope = fixture_rules::activate(&[
        (altar, &ALTAR),
        (threshold, &THRESHOLD),
        (other, &DOUBLE),
        (legend, &BLANK),
        (Card::Shock, &TAX),
    ]);
    for on_stack in [false, true] {
        let mut g = scenario(P);
        let first = spawn(&mut g, P, altar, Zone::Battlefield);
        let second = spawn(&mut g, P, threshold, Zone::Battlefield);
        let double = spawn(&mut g, P, other, Zone::Battlefield);
        let add = put(&mut g, P, "Angel of Vitality", Zone::Battlefield);
        spawn(&mut g, P, legend, Zone::Battlefield);
        let spell = put(&mut g, P, "Grizzly Bears", Zone::Hand);
        let mut free = g.clone();
        act(&mut free, tap(first, GREEN));
        let choice = |id| {
            free.legal_actions().into_iter().find(|action|matches!(action, Action::ChooseReplacement{source,..} if source.card==id)).unwrap()
        };
        let bad = choice(double);
        let good = choice(add);
        if on_stack {
            cast(&mut g, spell, None);
            let id = g.state.stack.last().unwrap().id;
            act(&mut g, Action::Pass);
            let denial = put(&mut g, P.other(), "Shock", Zone::Hand);
            cast(&mut g, denial, None);
            g.state.players[P.index()].mana = TWO_GREEN;
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            act(&mut g, Action::SelectStackPayment { id });
            act(&mut g, Action::ConfirmStackPayments);
        } else {
            g.state.players[P.index()].mana = [0; 6];
            act(&mut g, Action::AnnounceCast { card: spell });
        }
        branch(&mut g, tap(first, GREEN));
        assert!(g.observe(P.other()).life_gain_replacement_choice.is_none());
        reject(&mut g, bad);
        let eligible = g.observe(P).life_gain_replacement_choice.unwrap().effects;
        assert_eq!(eligible.len(), 1);
        assert_eq!(eligible[0].source, g.object_ref(add));
        branch(&mut g, good);
        assert_eq!(g.state.players[P.index()].life, 24);
        branch(&mut g, tap(second, GREEN));
        if on_stack {
            branch(
                &mut g,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 4, 0],
                },
            );
        } else {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn a_paid_filter_cannot_spend_the_last_tap_reserved_for_the_spell() {
    use rustmage_core::engine::funding::FundingState;
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p, "Dryad of the Ilysian Grove", Zone::Battlefield);
        let shores = put(&mut g, p, "Unknown Shores", Zone::Battlefield);
        let first = put(&mut g, p, "Forest", Zone::Battlefield);
        let second = put(&mut g, p, "Swamp", Zone::Battlefield);
        let spell = put(&mut g, p, "Nyx Herald", Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        let setup = g.clone();
        act(&mut g, Action::AnnounceCast { card: spell });
        let filter = Action::AnnounceMana {
            card: shores,
            ability: 1,
            counter_payment: Counters::default(),
            production: GREEN,
        };
        let free = Action::TapGrantedMana {
            card: shores,
            grantor: g.object_ref(shores),
            production: GREEN,
        };
        let before = g.snapshot();
        let goal = g.funding_goal(g.state.announcing.as_ref().unwrap());
        let world = FundingState::from_game(&g, &goal);
        let step = world
            .action_moves(&goal)
            .into_iter()
            .find(|step| world.action(step) == filter)
            .unwrap();
        // Count completed inner payments. None can leave three mana for the
        // parent, no matter which colors Dryad grants to the other two lands.
        let mut explored = 0;
        assert!(!world.visit_applied_for(&step, Some(&goal), &mut |next| {
            explored += 1;
            next.reachable(&goal, &mut std::collections::HashSet::new())
        }));
        assert_eq!(explored, 0, "the filter leaves a locked mana shortfall");
        assert_eq!(g.snapshot(), before);
        let legal = g.legal_actions();
        assert!(legal.contains(&free));
        assert!(legal.contains(&tap(shores, [0, 0, 0, 0, 0, 1])));
        assert!(!legal.contains(&filter));
        reject(&mut g, filter.clone());

        let mut direct = g.clone();
        branch(&mut direct, free);
        for card in [first, second] {
            act(&mut direct, Action::TapMana { card });
        }
        pay(&mut direct);
        settle(&mut direct);
        assert!(direct.on_battlefield(spell));

        // With one extra mana, both routes must be offered. Pay the filter
        // first, then resume the exact spell and spend its green output.
        for bonus in [false, true] {
            let mut child = setup.clone();
            let spare = if bonus {
                let aura = put(&mut child, p, "Wolfwillow Haven", Zone::Battlefield);
                child.state.objects[aura as usize].attached_to = Some(child.object_ref(first));
                None
            } else {
                Some(put(&mut child, p, "Swamp", Zone::Battlefield))
            };
            act(&mut child, Action::AnnounceCast { card: spell });
            assert!(child.legal_actions().contains(&filter));
            branch(&mut child, filter.clone());
            act(&mut child, Action::TapMana { card: first });
            pay(&mut child);
            assert!(child.object_view(shores).tapped);
            act(&mut child, Action::TapMana { card: second });
            if let Some(card) = spare {
                act(&mut child, Action::TapMana { card });
            }
            pay(&mut child);
            settle(&mut child);
            assert!(child.on_battlefield(spell));
            assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        }

        // Neither mana from the Hawker can pay for the spell. The colorless
        // one can pay for Shores, leaving the restricted blue in the pool.
        let mut restricted = setup;
        let hawker = put(&mut restricted, p, "Omen Hawker", Zone::Battlefield);
        act(&mut restricted, tap(hawker, [0, 1, 0, 0, 0, 1]));
        act(&mut restricted, Action::AnnounceCast { card: spell });
        branch(&mut restricted, filter);
        act(
            &mut restricted,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, 1],
            },
        );
        for card in [first, second] {
            act(&mut restricted, Action::TapMana { card });
        }
        pay(&mut restricted);
        settle(&mut restricted);
        assert!(restricted.on_battlefield(spell));
        assert_eq!(restricted.state.players[p.index()].mana, [0, 1, 0, 0, 0, 0]);
        assert_eq!(g.snapshot(), before);
    }
}

#[test]
fn filters_cannot_supply_two_missing_colors_with_one_spare_mana() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        for _ in 0..4 {
            put(&mut g, p, "Unknown Shores", Zone::Battlefield);
        }
        for land in ["Forest", "Swamp", "Swamp"] {
            put(&mut g, p, land, Zone::Battlefield);
        }
        let card = put(&mut g, p, "Nyxborn Colossus", Zone::Hand);
        let definition = g.state.objects[card as usize].card;
        let (required, generic) = definition.cost();
        let goal = FundingGoal {
            actor: p,
            required,
            generic,
            reserve: None,
            source: None,
        };
        let mut world = FundingState::from_game(&g, &goal);
        world.set_purpose(g.spell_mana_purpose_for_card(p, card, definition));
        // Seven lands, but converting twice leaves only five mana for {3}{G}{G}{G}.
        assert!(
            !world.optimistic(&goal),
            "do not enumerate orders of the seven taps"
        );
        let mut visited = std::collections::HashSet::new();
        assert!(!world.reachable(&goal, &mut visited));
        assert!(visited.is_empty());
        let cast = Action::AnnounceCast { card };
        assert!(!g.legal_actions().contains(&cast));
        reject(&mut g, cast.clone());
        // A second Forest makes the same cast payable with a single conversion.
        put(&mut g, p, "Forest", Zone::Battlefield);
        assert!(g.legal_actions().contains(&cast));
    }
}

fn assert_filter_stops_before_payment(g: &Game, action: &Action) {
    use rustmage_core::engine::funding::FundingState;
    let goal = g.funding_goal(g.state.announcing.as_ref().unwrap());
    let world = FundingState::from_game(g, &goal);
    let step = world
        .action_moves(&goal)
        .into_iter()
        .find(|step| world.action(step) == *action)
        .unwrap();
    let mut explored = 0;
    world.visit_applied_for(&step, Some(&goal), &mut |_| {
        explored += 1;
        true
    });
    assert_eq!(explored, 0, "unfundable color choice for {action:?}");
}

#[test]
fn filter_output_can_be_fixed_or_deferred_when_one_conversion_is_left() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let shore = put(&mut g, p, "Unknown Shores", Zone::Battlefield);
        let other = put(&mut g, p, "Unknown Shores", Zone::Battlefield);
        let a = put(&mut g, p, "Swamp", Zone::Battlefield);
        let b = put(&mut g, p, "Swamp", Zone::Battlefield);
        let card = put(&mut g, p, "Nyx Herald", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        let filter = |production| Action::AnnounceMana {
            card: shore,
            ability: 1,
            counter_payment: Counters::default(),
            production,
        };
        let wrong = filter([0, 1, 0, 0, 0, 0]);
        let before = g.snapshot();
        // The second Shores cannot convert the last three mana and
        // still leave three for Nyx Herald.
        assert_filter_stops_before_payment(&g, &wrong);
        assert_eq!(g.snapshot(), before);
        let legal = g.legal_actions();
        assert!(!legal.contains(&wrong));
        assert!(legal.contains(&filter([0; 6])));
        assert!(legal.contains(&filter(GREEN)));
        reject(&mut g, wrong);
        for output in [GREEN, [0; 6]] {
            let mut child = g.clone();
            branch(&mut child, filter(output));
            act(&mut child, Action::TapMana { card: a });
            pay(&mut child);
            if output == [0; 6] {
                reject(
                    &mut child,
                    Action::ChooseMana {
                        production: [0, 1, 0, 0, 0, 0],
                    },
                );
                branch(&mut child, Action::ChooseMana { production: GREEN });
            }
            act(&mut child, Action::TapMana { card: b });
            act(&mut child, tap(other, [0, 0, 0, 0, 0, 1]));
            pay(&mut child);
            settle(&mut child);
            assert!(child.on_battlefield(card));
            assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        }
        assert_eq!(g.snapshot(), before);
    }
}

#[test]
fn filters_can_use_discounts_and_mana_that_cannot_pay_the_spell() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let shore = put(&mut g, p, "Unknown Shores", Zone::Battlefield);
        let lands = [(); 2].map(|_| put(&mut g, p, "Swamp", Zone::Battlefield));
        let card = put(&mut g, p, "Nyx Herald", Zone::Hand);
        let cast = Action::AnnounceCast { card };
        reject(&mut g, cast.clone());
        for discount in [false, true] {
            let mut child = g.clone();
            if discount {
                put(&mut child, p, "Blossoming Tortoise", Zone::Battlefield);
            } else {
                let hawker = put(&mut child, p, "Omen Hawker", Zone::Battlefield);
                act(&mut child, tap(hawker, [0, 1, 0, 0, 0, 1]));
            }
            branch(&mut child, cast.clone());
            if discount {
                branch(
                    &mut child,
                    Action::ActivateMana {
                        card: shore,
                        ability: 1,
                        payment: [0; 6],
                        counter_payment: Counters::default(),
                        production: GREEN,
                    },
                );
            } else {
                branch(
                    &mut child,
                    Action::AnnounceMana {
                        card: shore,
                        ability: 1,
                        counter_payment: Counters::default(),
                        production: GREEN,
                    },
                );
                act(
                    &mut child,
                    Action::PayCosts {
                        payment: [0, 0, 0, 0, 0, 1],
                    },
                );
            }
            for land in lands {
                act(&mut child, Action::TapMana { card: land });
            }
            pay(&mut child);
            settle(&mut child);
            assert!(child.on_battlefield(card));
            let blue = u32::from(!discount);
            assert_eq!(child.state.players[p.index()].mana, [0, blue, 0, 0, 0, 0]);
        }
    }
}

#[test]
fn filters_with_just_enough_taps_keep_only_green_or_an_open_color_choice() {
    for (p, forests, swamps) in [(Player::P0, 2, 2), (Player::P1, 1, 4)] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        for _ in 0..forests {
            put(&mut g, p, "Forest", Zone::Battlefield);
        }
        for _ in 0..swamps {
            put(&mut g, p, "Swamp", Zone::Battlefield);
        }
        let shores = [(); 3].map(|_| put(&mut g, p, "Unknown Shores", Zone::Battlefield));
        let card = put(&mut g, p, "Nyxborn Colossus", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        let legal = g.legal_actions();
        for shore in shores {
            let options: Vec<_> = legal
                .iter()
                .filter_map(|a| match a {
                    Action::AnnounceMana {
                        card,
                        ability: 1,
                        production,
                        ..
                    } if *card == shore => Some(*production),
                    _ => None,
                })
                .collect();
            assert_eq!(options, [GREEN, [0; 6]]);
            assert!(legal.contains(&tap(shore, [0, 0, 0, 0, 0, 1])));
        }
    }
}

#[test]
fn filters_cannot_use_one_land_for_two_missing_symbols() {
    for (p, spare) in [(Player::P0, false), (Player::P1, true)] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        for _ in 0..7 {
            put(&mut g, p, "Swamp", Zone::Battlefield);
        }
        let shores = [(); 3].map(|_| put(&mut g, p, "Unknown Shores", Zone::Battlefield));
        if spare {
            put(&mut g, p, "Unknown Shores", Zone::Battlefield);
        }
        let card = put(&mut g, p, "Nyxborn Colossus", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        let filter = |card, production| Action::AnnounceMana {
            card,
            ability: 1,
            counter_payment: Counters::default(),
            production,
        };
        let blue = [0, 1, 0, 0, 0, 0];
        if !spare {
            // There is enough total mana for four conversions. The three
            // Shores must all make green, even with a Swamp left over.
            assert_filter_stops_before_payment(&g, &filter(shores[0], blue));
        }
        let legal = g.legal_actions();
        for shore in shores {
            assert!(legal.contains(&filter(shore, GREEN)));
            assert!(legal.contains(&filter(shore, [0; 6])));
            assert_eq!(legal.contains(&filter(shore, blue)), spare);
            assert_eq!(legal.contains(&tap(shore, [0, 0, 0, 0, 0, 1])), spare);
        }
        if spare {
            // Once one source is committed to blue, the other three
            // must make green, even before the first activation resolves.
            act(&mut g, filter(shores[0], blue));
            let wrong = filter(shores[1], blue);
            assert_filter_stops_before_payment(&g, &wrong);
            let legal = g.legal_actions();
            assert!(!legal.contains(&wrong));
            assert!(legal.contains(&filter(shores[1], GREEN)));
            assert!(legal.contains(&filter(shores[1], [0; 6])));
            reject(&mut g, wrong);
        }
    }
}

#[test]
fn filters_keep_the_spell_in_view_during_another_activation() {
    let white = [1, 0, 0, 0, 0, 0];
    let blue = [0, 1, 0, 0, 0, 0];
    for (p, output) in [(Player::P0, white), (Player::P1, [0; 6])] {
        let mut g = scenario(p);
        g.state.players[p.index()].mana = [0; 6];
        let [first, second] = [(); 2].map(|_| put(&mut g, p, "Unknown Shores", Zone::Battlefield));
        let [a, b, c] = [(); 3].map(|_| put(&mut g, p, "Swamp", Zone::Battlefield));
        let card = put(&mut g, p, "Nyxborn Courser", Zone::Hand);
        let filter = |card, production| Action::AnnounceMana {
            card,
            ability: 1,
            counter_payment: Counters::default(),
            production,
        };
        for extra in [false, true] {
            let mut child = g.clone();
            let plains = extra.then(|| put(&mut child, p, "Plains", Zone::Battlefield));
            act(&mut child, Action::AnnounceCast { card });
            branch(&mut child, filter(first, output));
            // Blue can pay for the first filter. Without a Plains, the
            // Courser still needs white from both of these lands.
            let nested = filter(second, blue);
            if !extra {
                assert_filter_stops_before_payment(&child, &nested);
                reject(&mut child, nested.clone());
            }
            let legal = child.legal_actions();
            assert_eq!(legal.contains(&nested), extra);
            assert!(legal.contains(&filter(second, white)));
            assert!(legal.contains(&filter(second, [0; 6])));
            branch(&mut child, filter(second, if extra { blue } else { white }));
            act(&mut child, Action::TapMana { card: a });
            pay(&mut child);
            if extra {
                act(&mut child, Action::PayCosts { payment: blue });
            } else {
                act(&mut child, Action::TapMana { card: b });
                pay(&mut child);
            }
            if output == [0; 6] {
                reject(&mut child, Action::ChooseMana { production: blue });
                branch(&mut child, Action::ChooseMana { production: white });
            }
            if let Some(card) = plains {
                act(&mut child, Action::TapMana { card });
            }
            act(&mut child, Action::TapMana { card: c });
            pay(&mut child);
            settle(&mut child);
            assert!(child.on_battlefield(card));
            assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        }
    }
}
