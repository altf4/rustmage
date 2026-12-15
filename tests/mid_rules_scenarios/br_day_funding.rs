use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const MANA: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};
const RETURN: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 1,
        ]))],
        ..MANA
    }],
    ..CardRules::EMPTY
};
const DAY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        establishes_day_as_enters: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DAY_POWER: DynamicStats = DynamicStats {
    power: Some(StatExpr {
        value: StatValue::IsDayNight(DayNight::Day),
        multiplier: 1,
        offset: 0,
    }),
    toughness: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Cda,
    fragments: &[StaticAbilityFragment::DynamicStats(0, DAY_POWER)],
}];
const DRUID: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    static_groups: GROUPS,
    extras: &CardExtras {
        dynamic_stats: Some(DAY_POWER),
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        program: &[Instruction::AddMana(ManaProduction::TapSourcePowerChoice {
            mask: 2,
        })],
        ..MANA
    }],
    ..CardRules::EMPTY
};
fn mana(source: CardId, production: Mana) -> Action {
    Action::ActivateMana {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
        payment: [0; 6],
        production,
    }
}
#[test]
fn an_entry_during_mana_payment_establishes_day_for_a_later_power_based_producer() {
    let p = Player::P0;
    let druid = Card::from_name("Druid of the Cowl").unwrap();
    let _f = fixture_rules::activate(&[
        (Card::GrizzlyBears, &DAY),
        (druid, &DRUID),
        (Card::LlanowarElves, &RETURN),
    ]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let producer = spawn(&mut g, p, druid, Zone::Battlefield);
    let returned = put(&mut g, p, "Grizzly Bears", Zone::Exile);
    let spell = put(&mut g, p, "Chart a Course", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let cast = Action::AnnounceCast { card: spell };
    assert!(!g.legal_actions().contains(&cast));
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: g.object_ref(source),
        exiled: g.object_ref(returned),
        return_zone: Zone::Battlefield,
    });
    let entered = g.snapshot();
    let i = g
        .legal_actions()
        .iter()
        .position(|a| a == &cast)
        .expect("day-producing entry funds the spell");
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(&mut g, cast.clone());
    assert_eq!(indexed.snapshot(), g.snapshot());
    g.restore(&entered).unwrap();
    act(&mut g, cast);
    act(&mut g, mana(source, [0, 0, 0, 0, 0, 1]));
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    assert_eq!(g.object_view(returned).zone, Zone::Battlefield);
    assert_eq!(stats(&g, producer).0, 1);
    act(&mut g, mana(producer, [0, 1, 0, 0, 0, 0]));
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, spell);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}
#[test]
fn materialized_funding_events_retain_the_projected_day_or_night_designation() {
    let p = Player::P1;
    let g = scenario(p);
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let mut world = FundingState::from_game(&g, &goal);
    for designation in [Some(DayNight::Day), Some(DayNight::Night), None] {
        world.day_night = designation;
        assert_eq!(
            world.projected_event_game().observe(p).day_night,
            designation
        );
    }
}

#[test]
fn an_ordinary_return_of_a_daybound_creature_establishes_day_for_the_projected_mana_window() {
    const BOUND: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            bound_face: Some(DayNight::Day),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let p = Player::P1;
    let druid = Card::from_name("Druid of the Cowl").unwrap();
    let _f = fixture_rules::activate(&[
        (Card::GrizzlyBears, &BOUND),
        (Card::LlanowarElves, &RETURN),
        (druid, &DRUID),
    ]);
    let mut g = scenario(p);
    let source = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let producer = spawn(&mut g, p, druid, Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Exile);
    let spell = put(&mut g, p, "Chart a Course", Zone::Hand);
    g.state.exile_links.push(ExileLink {
        ability_origin: None,
        source: g.object_ref(source),
        exiled: g.object_ref(bear),
        return_zone: Zone::Battlefield,
    });
    g.state.players[p.index()].mana = [0; 6];
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, mana(source, [0, 0, 0, 0, 0, 1]));
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    act(&mut g, mana(producer, [0, 1, 0, 0, 0, 0]));
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, spell);
}

#[test]
fn sacrificing_the_aura_that_suppresses_daybound_unlocks_the_night_faces_mana() {
    check_night_mana(false);
}

#[test]
fn sacrificing_the_copy_source_restores_daybound_and_unlocks_the_night_faces_mana() {
    check_night_mana(true);
}

fn check_night_mana(copy: bool) {
    const FRONT: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            bound_face: Some(DayNight::Day),
            transforming_double_face: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const BACK: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            bound_face: Some(DayNight::Night),
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 1, 0, 0, 0, 0,
            ]))],
            ..MANA
        }],
        ..CardRules::EMPTY
    };
    const BLANK: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
        aura: Some(AuraSpec {
            kinds: 1,
            relation: -1,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            },
        }),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::RemoveAttachedAbilities],
        }],
        activated: RETURN.activated,
        ..CardRules::EMPTY
    };
    let p = Player::P1;
    let aura = Card::from_name("Witness Protection").unwrap();
    let rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FRONT),
        (Card::HillGiant, &BACK),
        (aura, &BLANK),
        (Card::LlanowarElves, &RETURN),
    ]);
    rules.pair_faces(Card::GrizzlyBears, Card::HillGiant);
    let mut g = scenario(p);
    let wolf = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    g.move_object(wolf, Zone::Battlefield);
    g.state.objects[wolf as usize].summoning_sick = false;
    let suppression = if copy {
        let source = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        g.apply_temporary_copy(
            g.object_ref(wolf),
            CopyRecipe::new(Card::from_name("Bear Cub").unwrap()),
            temporary_copy::CopyDeadline::WhileSource {
                source: g.object_ref(source),
            },
        );
        source
    } else {
        let aura = spawn(&mut g, p, aura, Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(wolf)));
        settle(&mut g);
        aura
    };
    g.become_day_night(DayNight::Night);
    assert_eq!(
        g.object_view(wolf).card,
        if copy {
            Card::from_name("Bear Cub").unwrap()
        } else {
            Card::GrizzlyBears
        }
    );
    let spell = put(&mut g, p, "Chart a Course", Zone::Hand);
    g.state.players[p.index()].mana = [0; 6];
    let mut manual = g.clone();
    act(&mut manual, mana(suppression, [0, 0, 0, 0, 0, 1]));
    assert_eq!(manual.object_view(wolf).card, Card::HillGiant);
    act(&mut manual, mana(wolf, [0, 1, 0, 0, 0, 0]));
    assert_eq!(manual.state.players[p.index()].mana, [0, 1, 0, 0, 0, 1]);

    // Both an existing payment projection and a fresh mana search must
    // find the same two activations as the individual actions above.
    let goal = FundingGoal {
        actor: p,
        required: [0, 1, 0, 0, 0, 0],
        generic: 1,
        reserve: None,
        source: None,
    };
    let before = g.snapshot();
    let world = FundingState::from_game(&g, &goal);
    assert!(
        world.cost_departures(&[g.object_ref(suppression)], Zone::Graveyard, &mut |next| {
            let restored =
                characteristic_query::CharacteristicQuery::in_world(next).object_view(wolf);
            assert_eq!(restored.card, Card::HillGiant);
            assert!(restored.temporary_copy.is_none());
            true
        })
    );
    let mut projected = world.clone();
    projected.prepare_entry_projection();
    assert!(projected.reachable(&goal, &mut Default::default()));
    assert!(world.reachable(&goal, &mut Default::default()));
    assert_eq!(g.snapshot(), before);

    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, mana(suppression, [0, 0, 0, 0, 0, 1]));
    assert_eq!(g.object_view(wolf).card, Card::HillGiant);
    act(&mut g, mana(wolf, [0, 1, 0, 0, 0, 0]));
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, spell);
}
