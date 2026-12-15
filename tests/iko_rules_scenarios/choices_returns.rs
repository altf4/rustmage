//! Exact return cohorts and post-movement choices.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const GRAVE_CREATURE: TargetRule = object(TargetZone::Graveyard, 1, 0);
const RETURN_COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Grouped {
                base: &GRAVE_CREATURE,
                constraint: TargetGroupConstraint::TotalManaValueAtMost(3),
            },
            min: 0,
            max: 2,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnAllTargetsToBattlefield,
            Instruction::ChooseEntryResultCounter(CounterKind::Deathtouch),
            Instruction::ChooseEntryResultCounter(CounterKind::Menace),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn counter_choices_are_ordered_and_follow_only_the_returned_incarnations() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RETURN_COUNTERS)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let small = put(&mut g, p, "Savannah Lions", Zone::Graveyard);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let outside = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    announce(&mut g, spell, &[Target::Card(small), Target::Card(bear)]);
    let mut stale = g.clone();
    stale.move_object(small, Zone::Exile);
    stale.move_object(small, Zone::Battlefield);
    resolve(&mut stale);
    let illegal = pick(&stale, small);
    reject(&mut stale, illegal);
    for _ in 0..2 {
        let choose = pick(&stale, bear);
        act(&mut stale, choose);
    }
    settle(&mut stale);
    assert!(stale.keywords(bear).contains(Keywords::MENACE));
    assert!(stale.keywords(bear).contains(Keywords::DEATHTOUCH));
    resolve(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    assert_eq!(g.object_view(small).zone, Zone::Battlefield);
    let not_returned = pick(&g, outside);
    reject(&mut g, not_returned);
    reject(&mut g, Action::FinishEffectChoice);
    let first = pick(&g, small);
    branch(&mut g, first);
    assert!(g.keywords(small).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(small).contains(Keywords::MENACE));
    let second = pick(&g, bear);
    branch(&mut g, second);
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::MENACE));
}

const RETURN_FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        one(GRAVE_CREATURE),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefield,
            Instruction::ReflexiveForEntryResult { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec {
            rule: object(TargetZone::Battlefield, 1, 1),
            min: 0,
            max: 1,
        }),
        program: &[Instruction::ReflexiveFight],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_returned_fighter_is_bound_before_aim_and_must_survive_the_response() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RETURN_FIGHT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bear)));
    let mut blocked = g.clone();
    put(
        &mut blocked,
        p.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    settle(&mut blocked);
    assert_eq!(blocked.object_view(bear).zone, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Battlefield);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishTargets);
    settle(&mut decline);
    assert_eq!(decline.object_view(giant).damage, 0);
    aim(&mut g, Target::Card(giant));
    let mut leaves = g.clone();
    leaves.move_object(bear, Zone::Exile);
    leaves.move_object(bear, Zone::Battlefield);
    settle(&mut leaves);
    assert_eq!(leaves.object_view(giant).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(giant).damage, 2);
}

const LESSER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            nontoken: true,
            relation: CastRelation::You,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
            Instruction::ReturnGraveyardCreatureBelowDepartureManaValue,
        ],
    }],
    ..CardRules::EMPTY
};

fn recover(g: &Game, card: CardId) -> Action {
    Action::SelectGraveyardReturn {
        object: g.object_ref(card),
    }
}

#[test]
fn departure_mana_value_limits_a_mandatory_choice_after_milling() {
    let source = Card::from_name("Nutrient Block").unwrap();
    let _fixture = fixture_rules::activate(&[(source, &LESSER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p, source, Zone::Battlefield);
    let old = put(&mut g, p, "Savannah Lions", Zone::Graveyard);
    let dead = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let fresh = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let equal = put(&mut g, p, "Hill Giant", Zone::Library);
    g.move_object(dead, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    resolve(&mut g);
    assert!(g.legal_actions().contains(&recover(&g, old)));
    assert_eq!(g.object_view(fresh).zone, Zone::Graveyard);
    for card in [dead, equal] {
        let invalid = recover(&g, card);
        reject(&mut g, invalid);
    }
    reject(&mut g, Action::FinishGraveyardReturn);
    let chosen = recover(&g, fresh);
    branch(&mut g, chosen);
    settle(&mut g);
    assert_eq!(g.object_view(fresh).zone, Zone::Hand);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
}

const FREE: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const DIFFERENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnDifferentNamedPermanents,
            players: PlayerSet::Controller,
            filter: FREE,
            amount: 0,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};
#[test]
fn graveyard_return_enforces_different_names_and_enters_lands_and_creatures_together() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &DIFFERENT)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let duplicate = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let instant = put(&mut g, p, "Negate", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    let mut none = g.clone();
    act(&mut none, Action::FinishEffectChoice);
    settle(&mut none);
    assert_eq!(none.object_view(land).zone, Zone::Graveyard);
    let choose = recover(&g, bear);
    act(&mut g, choose);
    for card in [duplicate, instant, other, aura] {
        let invalid = recover(&g, card);
        reject(&mut g, invalid);
    }
    let choose = recover(&g, land);
    act(&mut g, choose);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    branch(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    for card in [land, bear] {
        assert_eq!(g.object_view(card).zone, Zone::Battlefield);
    }
    assert_eq!(g.object_view(duplicate).zone, Zone::Graveyard);
}

const MILL_BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Each, MillAmount::Fixed(4)),
            Instruction::SelectMilled(MilledSelectionSpec {
                filter: MilledFilter::CreatureOfParityAnyOwner(ManaValueParity::Even),
                count: MilledCount::Range {
                    minimum: 1,
                    maximum: 1,
                },
                destination: MilledDestination::Battlefield,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
#[test]
fn even_milled_creatures_are_mandatory_across_owners_and_public_replacements() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &MILL_BOTH)]);
    let p = Player::P1;
    for replacement in [false, true] {
        let mut g = scenario(p);
        let old = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
        let mine = put(&mut g, p, "Grizzly Bears", Zone::Library);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Library);
        let odd = put(&mut g, p.other(), "Savannah Lions", Zone::Library);
        if replacement {
            put(&mut g, p.other(), "Rest in Peace", Zone::Battlefield);
        }
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, spell, None);
        resolve(&mut g);
        let select = |card| Action::SelectMilled {
            object: g.object_ref(card),
        };
        let actions = [old, mine, theirs, odd].map(select);
        assert!(g.legal_actions().contains(&actions[1]));
        reject(&mut g, actions[0].clone());
        reject(&mut g, actions[3].clone());
        reject(&mut g, Action::FinishMilledSelection);
        branch(&mut g, actions[2].clone());
        settle(&mut g);
        assert_eq!(g.object_view(theirs).zone, Zone::Battlefield);
        assert_eq!(g.object_view(theirs).controller, p);
        assert_eq!(g.object_view(theirs).owner, p.other());
        assert_eq!(
            g.object_view(mine).zone,
            if replacement {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}

const DELAY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileOwnedControlledPermanentsRemember,
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        other: true,
                        nonland: true,
                        ..FREE
                    },
                    amount: 0,
                    optional_skip: None,
                },
                Instruction::ScheduleStepWithExiledResult {
                    step: TriggerStep::End,
                    relation: CastRelation::Any,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnDelayedExiledPermanentsToOwners],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn group_blink_excludes_borrowed_objects_and_returns_only_same_exile_incarnations() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &DELAY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Scene of the Crime", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.state.objects[borrowed as usize].controller = p;
    let keep = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let lost = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, source, None);
    resolve(&mut g);
    resolve(&mut g);
    for card in [borrowed, land, source] {
        let illegal = pick(&g, card);
        reject(&mut g, illegal);
    }
    for card in [keep, lost] {
        let action = pick(&g, card);
        act(&mut g, action);
    }
    assert_eq!(g.object_view(keep).zone, Zone::Battlefield);
    branch(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert_eq!(g.object_view(keep).zone, Zone::Exile);
    g.move_object(lost, Zone::Graveyard);
    g.move_object(lost, Zone::Exile);
    g.move_object(source, Zone::Graveyard);
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(keep).zone, Zone::Battlefield);
    assert_eq!(g.object_view(lost).zone, Zone::Exile);
}

// Mutation cards here have no abilities beyond the alternative cost. All
// return effects in these cases belong to the permanent that was merged into.
const MERGE_COST: ManaCost = ManaCost {
    generic: 1,
    colored: [0, 0, 0, 0, 1, 0],
};
const MERGE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[MERGE_COST],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn add_component(g: &mut Game, p: Player, host: CardId, card: Card, on_top: bool) -> CardId {
    let part = spawn(g, p, card, Zone::Hand);
    act(
        g,
        Action::AnnounceMutate {
            card: part,
            face: CastFace::Normal,
            cost: MERGE_COST,
            origin: PaidCastOrigin::Ordinary,
            flash_surcharge: false,
        },
    );
    aim(g, Target::Card(host));
    pay(g);
    resolve(g);
    act(g, Action::ChooseMutationPlacement { on_top });
    part
}

fn order_components(g: &mut Game, p: Player, zone: Zone, ids: &[CardId]) {
    for &id in &ids[..ids.len() - 1] {
        let view = g.observe(p).merge_ordering_choice.unwrap();
        assert_eq!(view.destination, zone);
        assert!(g.observe(p.other()).merge_ordering_choice.is_none());
        let first = *view.components.iter().find(|o| o.card == id).unwrap();
        branch(g, Action::ChooseMergeOrder { first });
    }
}

fn destroy_merge(g: &mut Game, p: Player, host: CardId, ids: &[CardId]) {
    let kill = put(g, p, "Murder", Zone::Hand);
    cast(g, kill, Some(Target::Card(host)));
    resolve(g);
    order_components(g, p, Zone::Graveyard, ids);
    assert_eq!(g.state.stack.len(), 1);
}

fn finish_entrants(g: &mut Game) {
    for _ in 0..4 {
        if !matches!(g.state.pending, Pending::EntryTimestamp { .. }) {
            break;
        }
        let action = g
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::ChooseEntryTimestamp { .. }))
            .unwrap();
        branch(g, action);
    }
    settle(g);
}

#[test]
fn type_changing_death_returns_every_exact_component_in_one_batch_under_the_right_controller() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MERGE)]);
    let p = Player::P0;
    for (name, controller, kinds) in [
        ("Enduring Vitality", p, 32),
        ("Tom, Bert, and William", p.other(), 16),
    ] {
        let mut g = scenario(p);
        let host = put(&mut g, p, name, Zone::Battlefield);
        let first = add_component(&mut g, p, host, Card::GrizzlyBears, true);
        let last = add_component(&mut g, p, host, Card::GrizzlyBears, false);
        g.record_control(g.object_ref(host), p.other(), None);
        destroy_merge(&mut g, p, host, &[first, host, last]);
        assert_eq!(g.state.stack[0].controller, p.other());
        for stale in [None, Some(host), Some(first)] {
            let mut child = g.clone();
            if let Some(card) = stale {
                child.move_object(card, Zone::Exile);
                child.move_object(card, Zone::Graveyard);
            }
            resolve(&mut child);
            assert_eq!(
                child.state.pending,
                Pending::EntryTimestamp { player: controller }
            );
            for card in [host, first, last] {
                assert_eq!(child.object_view(card).zone, Zone::Graveyard);
            }
            finish_entrants(&mut child);
            for card in [host, first, last] {
                let view = child.object_view(card);
                if Some(card) == stale {
                    assert_eq!(view.zone, Zone::Graveyard);
                } else {
                    assert_eq!(view.zone, Zone::Battlefield);
                    assert_eq!(view.controller, controller);
                    assert_eq!(view.kinds, kinds);
                }
            }
        }
    }
}

#[test]
fn each_returned_land_aura_makes_its_own_legal_attachment_choice_before_any_enter() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MERGE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Old-Growth Troll", Zone::Battlefield);
    let part = add_component(&mut g, p, host, Card::GrizzlyBears, true);
    let lands = [0; 2].map(|_| put(&mut g, p, "Forest", Zone::Battlefield));
    let wrong = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    destroy_merge(&mut g, p, host, &[part, host]);
    let mut none = g.clone();
    for land in lands {
        none.move_object(land, Zone::Graveyard);
    }
    settle(&mut none);
    for card in [host, part] {
        assert_eq!(none.object_view(card).zone, Zone::Graveyard);
    }
    resolve(&mut g);
    for land in lands {
        let illegal = Action::ChooseAuraAttachment {
            object: g.object_ref(wrong),
        };
        reject(&mut g, illegal);
        assert_eq!(g.object_view(host).zone, Zone::Graveyard);
        assert_eq!(g.object_view(part).zone, Zone::Graveyard);
        let object = g.object_ref(land);
        branch(&mut g, Action::ChooseAuraAttachment { object });
    }
    finish_entrants(&mut g);
    for (card, land) in [part, host].into_iter().zip(lands) {
        let view = g.object_view(card);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(view.kinds, 32);
        assert_eq!(view.attached_to, Some(g.object_ref(land)));
        assert!(g.legal_actions().contains(&Action::TapGrantedMana {
            card: land,
            grantor: g.object_ref(card),
            production: [0, 0, 0, 0, 2, 0],
        }));
    }
}

// A trigger already waiting when its source reaches another public zone
// follows the first set of arrivals, including any surviving secondary card.
const FOLLOW_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceFromFirstPublicZoneToHand],
    }],
    ..CardRules::EMPTY
};

const REMOVE_SOURCE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Exile]),
    ..CardRules::EMPTY
};

#[test]
fn first_public_source_move_bounces_each_survivor_and_ignores_later_incarnations() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MERGE),
        (Card::HillGiant, &FOLLOW_SOURCE),
        (Card::from_name("Shock").unwrap(), &REMOVE_SOURCE),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let part = add_component(&mut g, p, host, Card::GrizzlyBears, false);
    assert_eq!(g.state.stack.len(), 1);
    let mut direct = g.clone();
    settle(&mut direct);
    for id in [host, part] {
        assert_eq!(direct.object_view(id).zone, Zone::Hand);
    }
    for zone in [Zone::Graveyard, Zone::Exile] {
        let mut child = g.clone();
        let spell = put(
            &mut child,
            p,
            if zone == Zone::Exile {
                "Shock"
            } else {
                "Murder"
            },
            Zone::Hand,
        );
        cast(&mut child, spell, Some(Target::Card(host)));
        resolve(&mut child);
        order_components(&mut child, p, zone, &[part, host]);
        let mut stale = child.clone();
        stale.move_object(host, Zone::Hand);
        stale.move_object(host, zone);
        settle(&mut stale);
        assert_eq!(stale.object_view(host).zone, zone);
        assert_eq!(stale.object_view(part).zone, Zone::Hand);
        settle(&mut child);
        assert_eq!(child.object_view(host).zone, Zone::Hand);
        assert_eq!(child.object_view(part).zone, Zone::Hand);
    }
}

const fn source_action(exile: bool, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            exile_self: exile,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program,
    }
}
const CRAFT_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[source_action(
        true,
        &[Instruction::ReturnCraftedSourceTransformed],
    )],
    ..CardRules::EMPTY
};
const TOP_SOURCE: CardRules = CardRules {
    activated: &[source_action(
        false,
        &[Instruction::PutSourceOnLibraryTop {
            origin: TargetZone::Battlefield,
        }],
    )],
    ..CRAFT_SOURCE
};

fn use_source(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
}

#[test]
fn putting_a_merged_source_on_top_remembers_only_the_owners_private_order() {
    let _fixture =
        fixture_rules::activate(&[(Card::GrizzlyBears, &MERGE), (Card::HillGiant, &TOP_SOURCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let first = add_component(&mut g, p, host, Card::GrizzlyBears, false);
    let second = add_component(&mut g, p, host, Card::GrizzlyBears, false);
    use_source(&mut g, host);
    resolve(&mut g);
    let mut other = g.clone();
    order_components(&mut g, p, Zone::Library, &[second, host, first]);
    order_components(&mut other, p, Zone::Library, &[host, first, second]);
    for (game, id) in [(&g, second), (&other, host)] {
        assert_eq!(game.top_library_card(p), Some(id));
        assert_eq!(
            game.observe(p).known_library_top[p.index()].unwrap().object,
            game.object_ref(id)
        );
        assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
    }
    assert_eq!(
        serde_json::to_value(g.observe(p.other())).unwrap(),
        serde_json::to_value(other.observe(p.other())).unwrap()
    );
}

#[test]
fn transformed_returns_check_each_physical_back_face_from_death_or_an_exile_cost() {
    let rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MERGE),
        (Card::HillGiant, &CRAFT_SOURCE),
    ]);
    let back = Card::from_name("Bear Cub").unwrap();
    rules.pair_faces(Card::GrizzlyBears, back);
    let p = Player::P0;
    for craft in [true, false] {
        let mut g = scenario(p);
        let host = put(
            &mut g,
            p,
            if craft {
                "Hill Giant"
            } else {
                "Ojer Pakpatiq, Deepest Epoch"
            },
            Zone::Battlefield,
        );
        let first = add_component(&mut g, p, host, Card::GrizzlyBears, false);
        let second = add_component(&mut g, p, host, Card::GrizzlyBears, false);
        let zone = if craft {
            use_source(&mut g, host);
            order_components(&mut g, p, Zone::Exile, &[host, first, second]);
            Zone::Exile
        } else {
            g.record_control(g.object_ref(host), p.other(), None);
            destroy_merge(&mut g, p, host, &[host, first, second]);
            Zone::Graveyard
        };
        let mut stale = g.clone();
        stale.move_object(first, Zone::Hand);
        stale.move_object(first, zone);
        resolve(&mut stale);
        finish_entrants(&mut stale);
        assert_eq!(stale.object_view(first).zone, zone);
        assert_eq!(stale.object_view(second).card, back);
        resolve(&mut g);
        finish_entrants(&mut g);
        for id in [first, second] {
            let view = g.object_view(id);
            assert_eq!(view.zone, Zone::Battlefield);
            assert_eq!(view.card, back);
            assert_eq!(view.controller, p);
            assert_eq!(view.tapped, !craft);
            assert_eq!(
                g.counter_count(id, CounterKind::Time),
                if craft { 0 } else { 3 }
            );
        }
        if craft {
            assert_eq!(g.object_view(host).zone, Zone::Exile);
        } else {
            assert_eq!(g.object_view(host).name, "Temple of Cyclical Time");
        }
    }
}

#[test]
fn face_down_source_that_cannot_turn_up_offers_every_exiled_component_in_either_order() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &MERGE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let grantor = put(&mut g, p, "Etrata, Deadly Fugitive", Zone::Battlefield);
    let host = put(&mut g, p, "Divination", Zone::Library);
    let entry = g.manifest_entry(g.object_ref(host), p).unwrap();
    g.stage_entries(vec![entry], None);
    assert!(!g.advance_entries());
    g.give_priority();
    let part = add_component(&mut g, p, host, Card::GrizzlyBears, false);
    assert!(g.is_face_down(g.object_ref(host)));
    let activate = Action::AnnounceCreatureGrant {
        source: g.object_ref(host),
        grantor: g.object_ref(grantor),
        ability: 0,
    };
    act(&mut g, activate);
    pay(&mut g);
    resolve(&mut g);
    order_components(&mut g, p, Zone::Exile, &[part, host]);
    let remaining = g.observe(p).resolution_free_casts.unwrap().remaining;
    assert_eq!(remaining, [g.object_ref(part), g.object_ref(host)]);
    for order in [[part, host], [host, part]] {
        let mut child = g.clone();
        for id in order {
            let object = child.object_ref(id);
            branch(
                &mut child,
                Action::CastExiledDuringResolution {
                    object,
                    face: CastFace::Normal,
                },
            );
            pay(&mut child);
            assert_eq!(
                child.state.stack.last().unwrap().cast.unwrap().payment,
                [0; 6]
            );
        }
        if matches!(child.state.pending, Pending::ResolutionCasts { .. }) {
            act(&mut child, Action::FinishResolutionCasts);
        }
        settle(&mut child);
        assert_eq!(child.object_view(host).zone, Zone::Graveyard);
        assert_eq!(child.object_view(part).zone, Zone::Battlefield);
        assert_eq!(child.hand_count(p), 2);
    }
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Exile);
    assert_eq!(g.object_view(part).zone, Zone::Exile);
}

const TRANSFORM_ATTACHED: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(object(TargetZone::Battlefield, 1 | 64, 1)),
        program: &[Instruction::ReturnDepartedSourceTransformedAttachedToTargetPermanent],
    }],
    ..MERGE
};

#[test]
fn an_attached_return_checks_the_back_face_and_attachment_legality_for_each_card() {
    let front = Card::from_name("Vengeful Strangler").unwrap();
    let back = Card::from_name("Bear Cub").unwrap();
    let rules =
        fixture_rules::activate(&[(front, &TRANSFORM_ATTACHED), (Card::GrizzlyBears, &MERGE)]);
    // CR 712.11b keeps the sorcery in the graveyard. CR 303.4h allows
    // the ordinary creature back face to enter without an attachment.
    rules.pair_faces(Card::HillGiant, Card::Divination);
    rules.pair_faces(Card::GrizzlyBears, back);
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = add_component(&mut g, p, host, front, false);
    let creature = add_component(&mut g, p, host, Card::GrizzlyBears, false);
    let target = put(&mut g, p.other(), "Savannah Lions", Zone::Battlefield);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(host)));
    resolve(&mut g);
    order_components(&mut g, p, Zone::Graveyard, &[host, creature, aura]);
    aim(&mut g, Target::Card(target));
    let mut stale = g.clone();
    stale.move_object(target, Zone::Exile);
    stale.move_object(target, Zone::Battlefield);
    settle(&mut stale);
    for id in [host, creature, aura] {
        assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
    }
    resolve(&mut g);
    finish_entrants(&mut g);
    assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    assert_eq!(
        g.object_view(aura).card,
        Card::from_name("Strangling Grasp").unwrap()
    );
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(target)));
    assert_eq!(g.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(g.object_view(creature).card, back);
    assert!(g.object_view(creature).attached_to.is_none());
}
