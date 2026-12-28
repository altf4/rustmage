//! Optional payments, search receipts and cast-dependent stack copies.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const NO_FILTER: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

// The event observer is covered separately. Isolate the second trigger from
// payment through resolution, including a source that has already left play.
const PAY_TO_BLINK: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayMana {
                    cost: ManaCost {
                        generic: 1,
                        colored: [0; 6],
                    },
                    skip: 1,
                },
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(object(TargetZone::Battlefield, 1 | 16, 0)),
            program: &[Instruction::BlinkImmediately {
                counter: None,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn paying_creates_a_separate_targeted_blink_and_returns_a_borrowed_card_to_its_owner() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &PAY_TO_BLINK)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Hand);
    let borrowed = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut g, p, "Urza's Sylex", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    g.record_control(g.object_ref(borrowed), p, None);
    g.add_counter(borrowed, CounterKind::PlusOne, 2);
    let first = g.object_ref(borrowed);
    cast(&mut g, source, None);
    resolve(&mut g);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    g.move_object(source, Zone::Graveyard);
    resolve(&mut g);
    let target = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    reject(&mut g, target(borrowed));
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_ref(borrowed), first);
    let mana = g.state.players[p.index()].mana[5];
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(g.state.players[p.index()].mana[5], mana - 1);
    reject(&mut g, target(enemy));
    reject(&mut g, target(land));
    assert!(g.legal_actions().contains(&target(artifact)));
    branch(&mut g, target(borrowed));
    assert_eq!(g.object_ref(borrowed), first);
    let mut stale = g.clone();
    stale.move_object(borrowed, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(borrowed).zone, Zone::Hand);
    settle(&mut g);
    assert_ne!(g.object_ref(borrowed), first);
    assert_eq!(g.object_view(borrowed).zone, Zone::Battlefield);
    assert_eq!(g.object_view(borrowed).controller, p.other());
    assert_eq!(g.counter_count(borrowed, CounterKind::PlusOne), 0);
}

const PUT_BACK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::Damage(3),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::BottomHand,
                players: PlayerSet::Controller,
                filter: NO_FILTER,
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn drawing_requires_a_completed_private_bottom_choice_after_damage() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &PUT_BACK)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let top = put(&mut g, p, "Island", Zone::Library);
    let other = put(&mut g, p.other(), "Mountain", Zone::Hand);
    let mut empty = g.clone();
    cast(&mut empty, spell, Some(Target::Card(victim)));
    resolve(&mut empty);
    assert!(empty.observe(p.other()).effect_choice.is_none());
    act(&mut empty, Action::DeclineEffectPayment);
    settle(&mut empty);
    assert_eq!(empty.hand_count(p), 0);
    let choice = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(victim)));
    let mut gone = g.clone();
    gone.move_object(victim, Zone::Exile);
    settle(&mut gone);
    assert_eq!(gone.object_view(top).zone, Zone::Library);
    resolve(&mut g);
    assert_eq!(g.object_view(victim).damage, 3);
    assert!(g.observe(p.other()).effect_choice.is_none());
    let invalid = Action::BottomHandCard {
        object: g.object_ref(other),
    };
    reject(&mut g, invalid);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    assert_eq!(decline.object_view(choice).zone, Zone::Hand);
    let object = g.object_ref(choice);
    branch(&mut g, Action::BottomHandCard { object });
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].library[0], choice);
    assert_eq!(g.object_view(top).zone, Zone::Hand);
}

const PAID_SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Blue),
                minimum: 1,
                skip: 2,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ManaSpentOfColor(ChoiceColor::Black),
                minimum: 1,
                skip: 1,
            },
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Graveyard,
                tapped: false,
                reveal: false,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnUpToGraveyardToHand {
                    kinds: 1 | 2 | 16 | 32 | 64 | 256,
                },
                players: PlayerSet::Controller,
                filter: NO_FILTER,
                amount: 2,
                optional_skip: None,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn actual_colored_payment_gates_a_required_private_search_before_optional_recovery() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &PAID_SEARCH)]);
    let p = Player::P0;
    for spend_black in [false, true] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let land = put(&mut g, p, "Island", Zone::Graveyard);
        let enemy = put(&mut g, p.other(), "Mountain", Zone::Graveyard);
        let instant = put(&mut g, p, "Shock", Zone::Graveyard);
        let found = put(&mut g, p, "Grizzly Bears", Zone::Library);
        let burn = put(&mut g, p, "Shock", Zone::Library);
        g.state.players[p.index()].mana = if spend_black {
            [0, 1, 1, 0, 0, 1]
        } else {
            [0, 1, 0, 0, 0, 2]
        };
        cast(&mut g, spell, None);
        resolve(&mut g);
        if spend_black {
            reject(&mut g, Action::FinishSearch);
            assert!(
                g.legal_actions()
                    .contains(&Action::ChooseSearch { card: burn })
            );
            branch(&mut g, Action::ChooseSearch { card: found });
            assert_eq!(g.object_view(found).zone, Zone::Library);
            assert!(g.observe(p.other()).search_choice.is_none());
            assert!(g.observe(p.other()).zone_reveals.is_empty());
            act(&mut g, Action::FinishSearch);
            assert_eq!(g.object_view(found).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.object_view(found).zone, Zone::Library);
        }
        let recover = |g: &Game, card| Action::SelectGraveyardReturn {
            object: g.object_ref(card),
        };
        for id in [enemy, instant] {
            let invalid = recover(&g, id);
            reject(&mut g, invalid);
        }
        let mut none = g.clone();
        act(&mut none, Action::FinishGraveyardReturn);
        settle(&mut none);
        assert_eq!(none.hand_count(p), 0);
        let first = recover(&g, land);
        branch(&mut g, first);
        if spend_black {
            assert_eq!(g.object_view(land).zone, Zone::Graveyard);
            let next = recover(&g, found);
            branch(&mut g, next);
        } else if g.legal_actions().contains(&Action::FinishGraveyardReturn) {
            act(&mut g, Action::FinishGraveyardReturn);
        }
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Hand);
        assert_eq!(
            g.object_view(found).zone,
            if spend_black {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
    }
}

const ENTER_COPY: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: one(TargetRule::YourSpellKinds { kinds: 4 | 8 }),
        program: &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn spell_copy_requires_the_entry_cast_receipt_and_a_controlled_instant_or_sorcery() {
    let _fixture = fixture_rules::activate(&[(Card::HillGiant, &ENTER_COPY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let another = put(&mut g, p.other(), "Shock", Zone::Hand);
    let instant = put(&mut g, p, "Shock", Zone::Hand);
    let source = put(&mut g, p, "Hill Giant", Zone::Exile);
    let target = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    cast(&mut g, creature, None);
    act(&mut g, Action::Pass);
    cast(&mut g, another, Some(Target::Player(p)));
    act(&mut g, Action::Pass);
    cast(&mut g, instant, Some(Target::Player(p.other())));
    let mut uncast = g.clone();
    let other_source = put(&mut uncast, p, "Hill Giant", Zone::Battlefield);
    let blink = put(&mut uncast, p, "Planar Incision", Zone::Hand);
    cast(&mut uncast, blink, Some(Target::Card(other_source)));
    resolve(&mut uncast);
    assert_eq!(uncast.counter_count(other_source, CounterKind::PlusOne), 1);
    assert_eq!(uncast.state.pending, Pending::Priority);
    assert_eq!(uncast.state.stack.len(), 3);
    g.grant_exile_play_permission_with_expiry(
        p,
        g.object_ref(source),
        None,
        ExilePlayExpiry::WhileExiled,
    )
    .unwrap();
    act(&mut g, Action::AnnounceExile { card: source });
    pay(&mut g);
    resolve(&mut g);
    for card in [creature, another] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(card),
            },
        );
    }
    aim(&mut g, Target::Spell(instant));
    resolve(&mut g);
    let mut keep = g.clone();
    act(&mut keep, Action::FinishStackTargets);
    settle(&mut keep);
    assert_eq!(keep.state.players[p.other().index()].life_lost_this_turn, 4);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(target),
        },
    );
    act(&mut g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life_lost_this_turn, 2);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
}
