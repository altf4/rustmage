//! Controller-only choices, including payments in prospective mana worlds.
use crate::eld::branch;
use crate::support::*;
use Player::{P0, P1};
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const CREATURE: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    kinds: 1,
    source_only: false,
    other: false,
    nonland: false,
    tokens: None,
    subtype: None,
    artifact_enchantment_or_token: false,
};
const TARGET: TargetPlan = one(TargetRule::Player {
    opponent_only: true,
});

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn costs_use_current_color_and_subtypes_at_announcement_and_payment() {
    const COLOR: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::FilteredCost {
                        action: CostAction::Sacrifice,
                        any: &[CostMatch::Color(ChoiceColor::Black)],
                    },
                    filter: SacrificeFilter {
                        other: true,
                        ..CREATURE
                    },
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    const TAP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::MayPayCostsFor {
                    players: PlayerSet::Controller,
                    costs: &[ResolutionCost {
                        objects: Some(ResolutionObjectCost {
                            cost: AdditionalCost {
                                kind: EffectChoiceKind::FilteredCost {
                                    action: CostAction::TapPermanents(1),
                                    any: &[CostMatch::WithoutSubtype("Human")],
                                },
                                filter: CREATURE,
                            },
                            count: 1,
                        }),
                        ..ResolutionCost::FREE
                    }],
                    skip: 1,
                },
                Instruction::GainLife(PlayerSet::Controller, 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COLOR), (Card::Shock, &TAP)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let human = put(&mut g, P0, "Knight of Grace", Zone::Battlefield);
    let sick = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    g.state.objects[sick as usize].summoning_sick = true;
    let enemy = put(&mut g, P1, "Vampire Nighthawk", Zone::Battlefield);
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, activate.clone());
    let both = put(&mut g, P0, "Bloodtithe Harvester", Zone::Battlefield);
    branch(&mut g, activate);
    for id in [source, human, sick, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(both);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    assert!(g.object_view(source).tapped);
    assert_eq!(g.object_view(both).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);

    let spell = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    resolve(&mut g);
    for id in [source, human, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(sick);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    branch(&mut g, Action::PayResolutionMana { payment: [0; 6] });
    settle(&mut g);
    assert!(g.object_view(sick).tapped);
    assert_eq!(g.state.players[0].life, 21);
}

#[test]
fn private_followup_requires_an_actual_nonblack_exile() {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(
            TARGET,
            &[
                Instruction::RevealTargetHandMayExileNonlandThenExileOwnUnlessColor(
                    ChoiceColor::Black,
                ),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &EXILE)]);
    let mut g = scenario(P1);
    let source = put(&mut g, P1, "Shock", Zone::Hand);
    let spare = put(&mut g, P1, "Swamp", Zone::Hand);
    let other = put(&mut g, P1, "Bear Cub", Zone::Hand);
    let target = put(&mut g, P0, "Grizzly Bears", Zone::Hand);
    let black = put(&mut g, P0, "Bloodtithe Harvester", Zone::Hand);
    let land = put(&mut g, P0, "Plains", Zone::Hand);
    cast(&mut g, source, Some(Target::Player(P0)));
    resolve(&mut g);
    let [denied, free, taxed, payment] =
        [land, black, target, spare].map(|id| Action::ChooseHandCard {
            object: Some(g.object_ref(id)),
        });
    assert!(g.observe(P1).known_hand.contains(&g.object_ref(land)));
    reject(&mut g, denied);
    let mut declined = g.clone();
    branch(&mut declined, Action::ChooseHandCard { object: None });
    settle(&mut declined);
    assert_eq!(declined.object_view(target).zone, Zone::Hand);
    let mut exempt = g.clone();
    branch(&mut exempt, free);
    settle(&mut exempt);
    assert_eq!(exempt.object_view(black).zone, Zone::Exile);
    assert_eq!(exempt.object_view(spare).zone, Zone::Hand);
    branch(&mut g, taxed);
    assert_eq!(g.object_view(target).zone, Zone::Exile);
    assert_eq!(g.actor(), Some(P1));
    assert!(g.observe(P0).hand_choice.is_none());
    reject(&mut g, Action::ChooseHandCard { object: None });
    branch(&mut g, payment);
    settle(&mut g);
    assert_eq!(g.object_view(spare).zone, Zone::Exile);
    assert!(!g.observe(P0).known_hand.contains(&g.object_ref(other)));
}

#[test]
fn moving_an_opposing_adventure_is_optional_even_after_an_empty_hand() {
    const TAKE: CardRules = CardRules {
        effect: Effect::Spell(
            TARGET,
            &[
                Instruction::RevealHandDiscard { excluded_kinds: 2 },
                Instruction::MayPutTargetPlayersExiledAdventureInGraveyard,
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &TAKE)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Shock", Zone::Hand);
    let own = put(&mut g, P0, "Picnic Ruiner", Zone::Exile);
    let plain = put(&mut g, P1, "Grizzly Bears", Zone::Exile);
    let adventure = put(&mut g, P1, "Questing Druid", Zone::Exile);
    cast(&mut g, source, Some(Target::Player(P1)));
    resolve(&mut g);
    for id in [own, plain] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(adventure).zone, Zone::Exile);
    let object = g.object_ref(adventure);
    branch(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.object_view(adventure).zone, Zone::Graveyard);
}

#[test]
fn choosing_an_ally_pays_the_damage_instruction_even_when_prevented() {
    const HURT: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::DamageChosenPermanent(2),
                    players: PlayerSet::Controller,
                    filter: SacrificeFilter {
                        other: true,
                        ..CREATURE
                    },
                    amount: 1,
                    optional_skip: Some(1),
                },
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HURT)]);
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Hill Giant", Zone::Hand);
    let ally = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    g.add_counter(ally, CounterKind::Shield, 1);
    cast(&mut g, source, None);
    resolve(&mut g);
    resolve(&mut g);
    for id in [source, enemy] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    let mut decline = g.clone();
    branch(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[0].cards_drawn_this_turn, 0);
    let object = g.object_ref(ally);
    branch(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.counter_count(ally, CounterKind::Shield), 0);
    assert_eq!(g.object_view(ally).damage, 0);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn private_order_uses_only_surviving_graveyard_targets() {
    const ORDER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: usize::MAX,
            }),
            &[
                Instruction::PutOwnGraveyardTargetsOnTop,
                Instruction::Draw(PlayerSet::Controller, 1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &ORDER)]);
    let mut g = scenario(P1);
    let source = put(&mut g, P1, "Shock", Zone::Hand);
    let [first, second, stale, extra] = ["Bear Cub", "Grizzly Bears", "Hill Giant", "Goblin Piker"]
        .map(|name| put(&mut g, P1, name, Zone::Graveyard));
    announce(
        &mut g,
        source,
        &[
            Target::Card(first),
            Target::Card(second),
            Target::Card(stale),
        ],
    );
    g.move_object(stale, Zone::Exile);
    g.move_object(stale, Zone::Graveyard);
    resolve(&mut g);
    for id in [stale, extra] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEffectObject { object });
    }
    let selected = g.object_ref(second);
    let object = g.object_ref(first);
    let mut alternate = g.clone();
    branch(&mut alternate, Action::ChooseEffectObject { object });
    branch(&mut g, Action::ChooseEffectObject { object: selected });
    let opponent = |game: &Game| serde_json::to_value(game.observe(P0)).unwrap();
    assert_eq!(opponent(&g), opponent(&alternate));
    reject(&mut g, Action::ChooseEffectObject { object: selected });
    assert!(g.observe(P0).effect_choice.is_none());
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    branch(
        &mut alternate,
        Action::ChooseEffectObject { object: selected },
    );
    settle(&mut alternate);
    branch(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(alternate.object_view(first).zone, Zone::Hand);
    assert_eq!(opponent(&g), opponent(&alternate));
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert_eq!(g.state.players[1].library.last(), Some(&first));
    assert_eq!(g.object_view(stale).zone, Zone::Graveyard);
    assert!(!g.observe(P0).known_hand.contains(&g.object_ref(second)));
}
