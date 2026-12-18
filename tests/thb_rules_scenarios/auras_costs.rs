//! Added generic costs from live, granted and duration-limited abilities.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object};
use rustmage_core::{cards::*, engine::*};

const TARGET_TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentTargetTax {
            kinds: 1 | 32,
            generic: 1,
        }],
    }],
    ..CardRules::EMPTY
};

const TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(1 | 32)),
            TargetSpec::one(object(1 | 32)),
        ]),
        &[
            Instruction::Tap,
            Instruction::SelectGroup(1),
            Instruction::Tap,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_surviving_grant_counts_once_per_target_even_when_both_types_match() {
    let _scope = fixture_rules::activate(&[(Card::GoblinPiker, &TARGET_TAX), (Card::Shock, &TWO)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let them = p.other();
    let first = spawn(&mut g, them, Card::GoblinPiker, Zone::Battlefield);
    let dual = put(&mut g, them, "Bamboo Grove Archer", Zone::Battlefield);
    let ally = put(&mut g, them, "Glorious Anthem", Zone::Battlefield);
    let own = spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    let pick = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    let check = |g: &Game, a, b, tax| {
        let mut child = g.clone();
        child.state.players[p.index()].mana = [0, 0, 0, 1, 0, tax];
        branch(&mut child, Action::AnnounceCast { card: spell });
        branch(&mut child, pick(a));
        branch(&mut child, pick(b));
        pay(&mut child);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
    };
    check(&g, dual, dual, 1);
    check(&g, first, ally, 2);
    check(&g, dual, own, 1);
    let exact = g.object_ref(dual);
    g.remove_abilities_exact(&[exact], exact, p, AnimationDuration::Permanent);
    check(&g, dual, dual, 0);
    spawn(&mut g, them, Card::GoblinPiker, Zone::Battlefield);
    check(&g, dual, dual, 1);
    check(&g, ally, dual, 3);
    let mut short = g.clone();
    short.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    branch(&mut short, Action::AnnounceCast { card: spell });
    branch(&mut short, pick(ally));
    reject(&mut short, pick(dual));
    branch(&mut short, pick(ally));
    pay(&mut short);
    let provider = g.object_ref(first);
    g.remove_abilities_exact(&[provider], provider, p, AnimationDuration::Permanent);
    check(&g, ally, dual, 2);
    check(&g, first, own, 0);
}

const LOYALTY_TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentPlaneswalkerLoyaltyActivationTax(1)],
    }],
    ..CardRules::EMPTY
};
const PLUS: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    sorcery: true,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        PLUS,
        ActivatedAbility {
            cost: ActivationCost::ZERO,
            ..PLUS
        },
    ],
    ..CardRules::EMPTY
};
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
#[test]
fn loyalty_increase_follows_opposing_planeswalkers_and_locks_before_funding() {
    let card = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &LOYALTY_TAX),
        (card, &WALKER),
        (Card::GrizzlyBears, &WALKER),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let a = spawn(&mut g, p, card, Zone::Battlefield);
    let b = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    g.add_counter(a, CounterKind::Loyalty, 4);
    spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let one = spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
    spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, activate(a, 0));
    assert!(g.legal_actions().contains(&activate(a, 1)));
    assert!(g.legal_actions().contains(&activate(b, 0)));
    g.state.players[p.index()].mana[5] = 1;
    reject(&mut g, activate(a, 0));
    let mut blanked = g.clone();
    let provider = blanked.object_ref(one);
    blanked.remove_abilities_exact(&[provider], provider, p, AnimationDuration::Permanent);
    branch(&mut blanked, activate(a, 0));
    assert_eq!(blanked.mana_payment_domain().unwrap().generic, 1);
    g.state.players[p.index()].mana[5] = 2;
    branch(&mut g, activate(a, 0));
    g.move_object(one, Zone::Graveyard);
    assert_eq!(g.mana_payment_domain().unwrap().generic, 2);
    pay(&mut g);
    assert_eq!(g.counter_count(a, CounterKind::Loyalty), 5);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    reject(&mut g, activate(a, 0));
}

#[test]
fn added_mana_window_permits_sacrificing_the_loyalty_counter_prohibition() {
    const ONE: Mana = [0, 0, 0, 0, 0, 1];
    const BARRIER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            sorcery: false,
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(ONE))],
            ..PLUS
        }],
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CounterProhibition(64)],
        }],
        ..CardRules::EMPTY
    };
    let walker = Card::from_name("Ajani, Caller of the Pride").unwrap();
    let barrier = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &LOYALTY_TAX),
        (walker, &WALKER),
        (barrier, &BARRIER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let a = spawn(&mut g, p, walker, Zone::Battlefield);
    g.add_counter(a, CounterKind::Loyalty, 4);
    let b = spawn(&mut g, p, barrier, Zone::Battlefield);
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, activate(a, 0));
    spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
    branch(&mut g, activate(a, 0));
    branch(
        &mut g,
        Action::ActivateMana {
            card: b,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: ONE,
        },
    );
    pay(&mut g);
    assert_eq!(g.object_view(b).zone, Zone::Graveyard);
    assert_eq!(g.counter_count(a, CounterKind::Loyalty), 5);
}
