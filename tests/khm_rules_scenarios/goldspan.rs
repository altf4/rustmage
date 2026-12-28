//! Indexed Treasure mana grants use the receiving permanent for their tap, sacrifice and mana origin.
use crate::support::*;
use rustmage as _;
use rustmage_core::CardName;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TREASURE: Card = Card::from_catalogue_id(5302);
const ZERO: Mana = [0; 6];
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const TWO_BLUE: Mana = [0, 2, 0, 0, 0, 0];
const TWO_BLACK: Mana = [0, 0, 2, 0, 0, 0];
const TWO_RED: Mana = [0, 0, 0, 2, 0, 0];
const GRANT: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
            subtype: "Treasure",
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::any_color(2))],
    }],
    ..CardRules::EMPTY
};
const LOCK_ARTIFACTS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ActivatedPermanentKindsProhibited(16)],
    }],
    ..CardRules::EMPTY
};
const TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerTax {
            amount: 2,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

fn token(g: &mut Game, p: Player) -> CardId {
    let first = g.state.objects.len();
    g.create_tokens(p, TREASURE, 1, false);
    (first..g.state.objects.len())
        .map(|n| n as CardId)
        .find(|&id| g.object_view(id).has_subtype("Treasure"))
        .unwrap()
}
fn grant(g: &Game, giver: CardId, recipient: CardId, production: Mana) -> Action {
    Action::AnnounceGrantedManaTemplate {
        source: g.object_ref(recipient),
        grantor: g.object_ref(giver),
        ability: 0,
        production,
    }
}
fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..120 {
        if done(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("expected decision before the turn cutoff");
}
fn both(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let mut indexed = g.clone();
    let p = g.actor().unwrap();
    let i = g.legal_actions().iter().position(|a| *a == action).unwrap();
    indexed.apply_index(p, indexed.revision(), i).unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
}
fn double_mana(g: &mut Game, giver: CardId, source: CardId, amount: Mana) {
    let action = grant(g, giver, source, amount);
    both(g, action);
    let observation = g.observe(g.actor().unwrap());
    let item = observation.announcing.as_ref().unwrap();
    let physical = item.source().unwrap();
    assert_eq!(physical.object, g.object_ref(source));
    assert_eq!(physical.card, g.object_view(giver).card);
    let instance = item.attachment_trigger.as_ref().unwrap();
    assert_eq!(instance.grantor, g.object_ref(giver));
    assert_eq!(instance.recipient, physical.object);
    pay(g);
    if matches!(g.state.pending, Pending::EffectMana { .. }) {
        act(g, Action::ChooseMana { production: amount });
    }
}

#[test]
fn each_controlled_treasure_keeps_its_own_ability_and_can_tap_and_sacrifice_for_two_of_one_color() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = ZERO;
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ours = token(&mut g, p);
    let hound = put(&mut g, p, "Goldhound", Zone::Battlefield);
    let wrong_artifact = put(&mut g, p, "Candy Trail", Zone::Battlefield);
    let enemy = token(&mut g, p.other());
    let spyglass = put(&mut g, p.other(), "Sorcerous Spyglass", Zone::Battlefield);
    let hound_name = CardName::from_name("Goldhound").unwrap();
    g.set_entry_value(
        g.object_ref(spyglass),
        EntryChoiceValue::CardName(hound_name),
    );
    assert!(g.named_activation_prohibited(hound));
    let available = g.legal_actions();
    for source in [ours, hound] {
        for color in 0..5 {
            let mut two = ZERO;
            two[color] = 2;
            assert!(available.contains(&grant(&g, provider, source, two)));
        }
        let mixed = grant(&g, provider, source, [0, 1, 1, 0, 0, 0]);
        let colorless = grant(&g, provider, source, [0, 0, 0, 0, 0, 2]);
        reject(&mut g, mixed);
        reject(&mut g, colorless);
        let nonmana = Action::AnnounceSubtypeGrant {
            source: g.object_ref(source),
            grantor: g.object_ref(provider),
            ability: 0,
        };
        reject(&mut g, nonmana);
    }
    for source in [provider, wrong_artifact, enemy] {
        let action = grant(&g, provider, source, TWO_BLUE);
        reject(&mut g, action);
    }
    let mut ordinary = g.clone();
    choose(
        &mut ordinary,
        |a| matches!(a,Action::ActivateMana{card,production,..} if *card==ours && *production==BLUE),
    );
    assert_eq!(ordinary.state.players[p.index()].mana, BLUE);
    assert_ne!(ordinary.object_view(ours).zone, Zone::Battlefield);
    double_mana(&mut g, provider, hound, TWO_BLUE);
    assert_eq!(g.state.players[p.index()].mana, TWO_BLUE);
    assert_eq!(g.object_view(hound).zone, Zone::Graveyard);
    assert_eq!(g.object_view(ours).zone, Zone::Battlefield);
    assert_eq!(g.object_view(provider).zone, Zone::Battlefield);
}

#[test]
fn a_single_treasure_funds_a_two_mana_cast_and_receipts_credit_both_units_to_the_sacrificed_source()
{
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &GRANT),
        (Card::GrizzlyBears, &LOCK_ARTIFACTS),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    g.state.players[p.index()].mana = ZERO;
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ours = token(&mut g, p);
    let hexblade = put(&mut g, p, "Hired Hexblade", Zone::Hand);
    let spell = Action::AnnounceCast { card: hexblade };
    let mut absent = g.clone();
    let kill = put(&mut absent, q, "Murder", Zone::Hand);
    act(&mut absent, Action::Pass);
    cast(&mut absent, kill, Some(Target::Card(provider)));
    settle(&mut absent);
    reject(&mut absent, spell.clone());
    let mut prohibited = g.clone();
    put(&mut prohibited, q, "Grizzly Bears", Zone::Battlefield);
    let action = grant(&prohibited, provider, ours, TWO_BLACK);
    reject(&mut prohibited, action);
    reject(&mut prohibited, spell.clone());
    let mut sacrifice_locked = g.clone();
    put(
        &mut sacrifice_locked,
        p,
        "Quark, Humble Proprietor",
        Zone::Battlefield,
    );
    let action = grant(&sacrifice_locked, provider, ours, TWO_BLACK);
    reject(&mut sacrifice_locked, action);
    reject(&mut sacrifice_locked, spell.clone());

    both(&mut g, spell);
    let wrong = grant(&g, provider, ours, TWO_RED);
    reject(&mut g, wrong);
    assert_eq!(g.object_view(ours).zone, Zone::Battlefield);
    double_mana(&mut g, provider, ours, TWO_BLACK);
    pay(&mut g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.treasure_mana_units, 2);
    assert_eq!(receipt.payment, TWO_BLACK);
    settle(&mut g);
    assert_eq!(g.object_view(hexblade).zone, Zone::Battlefield);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[p.index()].life, 19);
}

#[test]
fn a_grantor_returned_as_a_treasure_can_pay_its_own_granted_ability() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, p, "Vraska, the Silencer", Zone::Battlefield);
    let provider = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let first = g.object_ref(provider);
    let removal = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(provider)));
    advance(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionMana { .. })
    });
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(g.object_view(provider).controller, p);
    assert!(g.object_view(provider).has_subtype("Treasure"));
    assert!(g.object_view(provider).tapped);
    let blocked = grant(&g, provider, provider, TWO_BLUE);
    reject(&mut g, blocked);
    let turn = g.state.turn;
    advance(&mut g, |g| {
        g.state.turn > turn
            && g.state.active == p
            && g.state.step == Step::Main1
            && g.actor() == Some(p)
    });
    assert_ne!(g.object_ref(provider), first);
    reject(
        &mut g,
        Action::AnnounceGrantedManaTemplate {
            source: first,
            grantor: first,
            ability: 0,
            production: TWO_BLUE,
        },
    );
    let hound = put(&mut g, p, "Goldhound", Zone::Battlefield);
    let prior = g.object_ref(provider);
    double_mana(&mut g, provider, provider, TWO_BLUE);
    assert_eq!(g.object_view(provider).zone, Zone::Graveyard);
    assert_eq!(g.object_view(provider).owner, q);
    assert_eq!(g.state.players[p.index()].mana, TWO_BLUE);
    let stale = Action::AnnounceGrantedManaTemplate {
        source: g.object_ref(hound),
        grantor: prior,
        ability: 0,
        production: TWO_BLUE,
    };
    reject(&mut g, stale);
}

#[test]
fn canceling_an_attack_tax_can_reverse_the_granted_mana_sacrifice_or_retain_the_actual_payment() {
    let swift = Card::from_name("Swiftfoot Boots").unwrap();
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &GRANT), (swift, &TAX)]);
    let p = Player::P1;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = ZERO;
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let hound = put(&mut g, p, "Goldhound", Zone::Battlefield);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    spawn(&mut g, p.other(), swift, Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: attacker });
    let declaration = g.snapshot();
    let original = g.object_ref(hound);
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.pending, Pending::AttackPayment { player: p });
    double_mana(&mut g, provider, hound, TWO_BLUE);
    assert_eq!(g.object_view(hound).zone, Zone::Graveyard);
    reject(&mut g, Action::PayAttackCost { payment: BLUE });
    let mut paid = g.clone();
    both(&mut paid, Action::PayAttackCost { payment: TWO_BLUE });
    assert_eq!(paid.state.players[p.index()].mana, ZERO);
    assert_eq!(paid.state.attackers.len(), 1);
    act(&mut g, Action::AbortAttackPayment);
    let view = g.observe(p).mana_rollback.unwrap();
    assert_eq!(view.source, original);
    assert!(view.can_keep && view.can_reverse);
    let mut retained = g.clone();
    both(&mut retained, Action::ChooseManaRollback { keep: true });
    assert_eq!(retained.state.players[p.index()].mana, TWO_BLUE);
    assert_eq!(retained.object_view(hound).zone, Zone::Graveyard);
    both(&mut g, Action::ChooseManaRollback { keep: false });
    assert_eq!(g.snapshot(), declaration);
    assert_eq!(g.object_ref(hound), original);
}

#[test]
fn subtype_grants_reach_opponents_and_distinguish_sacrifice_from_tapping() {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SubtypeActivation {
                subtype: "Bear",
                creatures_only: false,
                controlled_only: false,
                condition: StatValue::Fixed(1),
                ability: 0,
            }],
        }],
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(TWO_BLACK))],
            ..GRANT.activated[0]
        }],
        ..GRANT
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[0].mana = ZERO;
    let giver = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let wrong = put(&mut g, p, "Forest", Zone::Battlefield);
    g.state.objects[bear as usize].tapped = true;
    g.state.objects[bear as usize].summoning_sick = true;
    let action = grant(&g, giver, bear, TWO_BLACK);
    let illegal = grant(&g, giver, wrong, TWO_BLACK);
    reject(&mut g, illegal);
    let mut gone = g.clone();
    gone.move_object(giver, Zone::Graveyard);
    reject(&mut gone, action.clone());
    let spell = put(&mut g, p, "Hired Hexblade", Zone::Hand);
    both(&mut g, Action::AnnounceCast { card: spell });
    double_mana(&mut g, giver, bear, TWO_BLACK);
    assert_eq!(g.state.players[0].mana, TWO_BLACK);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(giver).zone, Zone::Battlefield);
    pay(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
}
#[test]
fn subtype_grants_filter_creatures_and_follow_the_providers_hand() {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SubtypeActivation {
                subtype: "Treasure",
                creatures_only: true,
                controlled_only: false,
                condition: StatValue::Not(&StatValue::ControllerHandSize),
                ability: 0,
            }],
        }],
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 0,
            }],
            ..GRANT.activated[0]
        }],
        ..GRANT
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &PROVIDER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let giver = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let hound = put(&mut g, p, "Goldhound", Zone::Battlefield);
    let treasure = token(&mut g, p);
    let hand = put(&mut g, p.other(), "Island", Zone::Hand);
    let action = |id| Action::AnnounceSubtypeGrant {
        source: g.object_ref(id),
        grantor: g.object_ref(giver),
        ability: 0,
    };
    let [valid, invalid] = [hound, treasure].map(action);
    reject(&mut g, valid.clone());
    g.move_object(hand, Zone::Graveyard);
    reject(&mut g, invalid);
    let before = stats(&g, hound);
    both(&mut g, valid);
    pay(&mut g);
    g.move_object(giver, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, hound), (before.0 + 1, before.1));
}
#[test]
fn subtype_grants_and_conditional_source_activations_have_separate_origins() {
    const SOURCE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalActivation {
                condition: StatValue::AtLeast {
                    value: &StatValue::GraveyardCards,
                    minimum: 2,
                },
                ability: 0,
            }],
        }],
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..GRANT.activated[0]
        }],
        ..GRANT
    };
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let start = Action::AnnounceSourceGrant {
        source: g.object_ref(card),
        ability: 0,
    };
    put(&mut g, p, "Island", Zone::Graveyard);
    reject(&mut g, start.clone());
    let second = put(&mut g, p, "Swamp", Zone::Graveyard);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    both(&mut g, start);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    g.move_object(second, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert!(g.object_view(card).tapped);
}
