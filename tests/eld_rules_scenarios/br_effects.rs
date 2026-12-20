//! Interactions shared by the Eldraine graveyard, subtype and opponent-count effects.
use crate::eld::branch;
use crate::support::*;
use Player::{P0, P1};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const FOOD: Card = Card::from_catalogue_id(5246);
const fn revive(n: u32, guard: ActivationGuard) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(n),
                filter: SacrificeFilter {
                    kinds: 0,
                    keywords: Keywords::NONE,
                    nonland: false,
                    source_only: false,
                    other: false,
                    subtype: Some("Food"),
                    tokens: None,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        guard,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToBattlefield { tapped: false }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn sacrifice(g: &mut Game, ids: &[CardId]) {
    for &id in ids {
        let object = g.object_ref(id);
        branch(g, Action::ChooseAdditionalCost { object });
    }
    if g.state.announcing.is_some() {
        pay(g);
    }
}
#[test]
fn food_activations_pay_in_full_even_when_the_graveyard_source_has_already_returned() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[
            revive(1, ActivationGuard::Always),
            revive(3, ActivationGuard::OwnTurn),
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RETURN)]);
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Hill Giant", Zone::Graveyard);
    reject(&mut g, activate(card, 0));
    let foods = [
        spawn(&mut g, P0, FOOD, Zone::Battlefield),
        spawn(&mut g, P0, FOOD, Zone::Battlefield),
    ];
    reject(&mut g, activate(card, 1));
    let permanent = put(&mut g, P0, "Gingerbrute", Zone::Battlefield);
    g.state.step = Step::End;
    g.state.players[0].mana = [0; 6];
    let mut off_turn = g.clone();
    off_turn.state.active = P1;
    reject(&mut off_turn, activate(card, 1));
    branch(&mut off_turn, activate(card, 0));
    sacrifice(&mut off_turn, &[foods[0]]);
    branch(&mut off_turn, activate(card, 0));
    sacrifice(&mut off_turn, &[foods[1]]);
    assert_eq!(off_turn.state.stack.len(), 2);
    act(&mut off_turn, Action::Pass);
    act(&mut off_turn, Action::Pass);
    assert!(off_turn.on_battlefield(card));
    off_turn.move_object(card, Zone::Graveyard);
    settle(&mut off_turn);
    assert_eq!(off_turn.object_view(card).zone, Zone::Graveyard);
    branch(&mut g, activate(card, 1));
    sacrifice(&mut g, &[foods[0], permanent, foods[1]]);
    assert!(foods.iter().all(|&id| !g.on_battlefield(id)));
    assert_eq!(g.object_view(permanent).zone, Zone::Graveyard);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    settle(&mut g);
    assert!(g.on_battlefield(card) && !g.object_view(card).tapped);
}

#[test]
fn bottoming_follows_the_matched_creature_to_its_owners_library_only_once() {
    const BOTTOM: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: false,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutDeathEventOnLibraryBottom],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BOTTOM)]);
    let mut g = scenario(P0);
    let observer = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    g.move_object(enemy, Zone::Graveyard);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    let stolen = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    g.state.objects[stolen as usize].controller = P0;
    g.move_object(stolen, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    let mut stale = g.clone();
    stale.move_object(stolen, Zone::Hand);
    stale.move_object(stolen, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(stolen).zone, Zone::Graveyard);
    g.move_object(observer, Zone::Exile);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.state.players[1].library.first(), Some(&stolen));
    assert_eq!(g.object_view(observer).zone, Zone::Exile);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn live_changeling_is_both_a_recipient_of_the_chosen_type_and_a_fixed_type_return() {
    const TYPES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::ChooseCreatureType,
                Instruction::GrowCreaturesOfChosenType {
                    power: -3,
                    toughness: -3,
                },
                Instruction::ReturnCreatureSubtypeFromGraveyard("Knight"),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &TYPES)]);
    let mut g = scenario(P1);
    let victims = [
        put(&mut g, P0, "Grizzly Bears", Zone::Battlefield),
        put(&mut g, P1, "Three Tree Mascot", Zone::Battlefield),
    ];
    let spared = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let eligible = [
        put(&mut g, P1, "Three Tree Mascot", Zone::Graveyard),
        put(&mut g, P1, "Knight of Grace", Zone::Graveyard),
    ];
    let enemy = put(&mut g, P0, "Knight of Grace", Zone::Graveyard);
    let spell = put(&mut g, P1, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    branch(
        &mut g,
        Action::ChooseCreatureType {
            creature_type: CreatureType::from_name("Bear").unwrap(),
        },
    );
    settle(&mut g);
    for id in victims.into_iter().chain([enemy]) {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(eligible.iter().all(|&id| g.on_battlefield(id)));
    assert_eq!(stats(&g, eligible[0]), (2, 1));
    assert_eq!(stats(&g, spared), (3, 3));
}

#[test]
fn wall_destruction_only_hits_live_matching_targets_and_preserves_the_prior_block_lock() {
    const DESTROY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                min: 0,
                max: 3,
                rule: TargetRule::Any,
            }),
            &[
                Instruction::PreventTargetsBlockingThisTurn,
                Instruction::DestroyTargetsWithSubtype("Wall"),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &DESTROY)]);
    let mut g = scenario(P0);
    let attacker = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    let wall = put(&mut g, P1, "Wall of Runes", Zone::Battlefield);
    let stale = put(&mut g, P1, "Wall of Runes", Zone::Battlefield);
    let creature = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let unchosen = put(&mut g, P1, "Wall of Runes", Zone::Battlefield);
    let spell = put(&mut g, P0, "Shock", Zone::Hand);
    announce(&mut g, spell, &[wall, creature, stale].map(Target::Card));
    g.move_object(stale, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.object_view(stale).zone, Zone::Hand);
    assert_eq!(g.object_view(wall).zone, Zone::Graveyard);
    assert!(g.on_battlefield(creature));
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: creature,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker,
            blocker: unchosen,
        },
    );
}

#[test]
fn token_and_growth_amounts_count_opponents_of_the_resolver() {
    const COUNT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::CreateTokensScaled {
                    token: FOOD,
                    amount: AmountValue::Opponents,
                    tapped: false,
                },
                Instruction::GrowCreaturesScaled {
                    filter: CreatureFilter {
                        relation: 0,
                        other: false,
                        subtype: None,
                        keyword: Keywords::NONE,
                        attacking: false,
                        tokens: None,
                        artifact: false,
                    },
                    excluding_subtype: None,
                    amount: AmountValue::Opponents,
                    power: 1,
                    toughness: 0,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNT)]);
    let mut g = scenario(P1);
    let allied = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P1, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(
        g.state
            .objects
            .iter()
            .filter(|o| o.card == FOOD && o.controller == P1 && o.zone == Zone::Battlefield)
            .count(),
        1
    );
    assert_eq!(stats(&g, allied), (3, 2));
    assert_eq!(stats(&g, enemy), (2, 2));
}
