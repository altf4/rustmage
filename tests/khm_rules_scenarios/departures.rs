use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const FRONT: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::NontokenSacrificedOrPermanentDiscarded(CastRelation::Opponent),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfEventCardCanReturnFromGraveyard { skip: 1 },
            Instruction::ReturnEventCardToBattlefieldUnderControl,
        ],
    }],
    ..CardRules::EMPTY
};
const PAY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const VICTIM: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[PAY],
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[Instruction::TargetSacrificeDiscardOrLoseLife(3)],
            ..PAY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                colored: [0, 0, 1, 0, 0, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::UntapSource],
            ..PAY
        },
    ],
    ..CardRules::EMPTY
};
const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Discard(PlayerSet::Opponent, 2)],
    ),
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::GrizzlyBears,
                amount: 1,
                tapped: false,
            },
            Instruction::SacrificeOtherCreaturesRememberGraveyard,
        ],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn activate(source: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    }
}
fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn owned(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let mut branch = g.clone();
    let view = g.observe(g.actor().unwrap());
    let index = view.actions.iter().position(|a| *a == action).unwrap();
    branch
        .apply_index(g.actor().unwrap(), view.revision, index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), branch.snapshot());
    branch.restore(&saved).unwrap();
    act(&mut branch, action);
    assert_eq!(g.snapshot(), branch.snapshot());
}
fn discard_two(g: &mut Game, p: Player, first: CardId, second: CardId) {
    let spell = put(g, p, "Opt", Zone::Hand);
    cast(g, spell, None);
    pair(g);
    assert!(g.observe(p).actions.is_empty());
    act(g, Action::Discard { card: first });
    act(g, Action::Discard { card: second });
}
fn lantern(g: &mut Game, source: CardId, target: Player) {
    act(g, activate(source, 0));
    act(
        g,
        Action::ChooseTarget {
            target: Target::Player(target),
        },
    );
    pay(g);
    pair(g);
}

#[test]
fn the_activator_can_sacrifice_a_stolen_card_and_tergrid_resolves_above_the_payment() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &FRONT), (Card::GrizzlyBears, &VICTIM)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let god = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let stolen = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.change_controller(g.object_ref(stolen), p.other());
        act(&mut g, Action::Pass);
        act(&mut g, activate(stolen, 0));
        pay(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        assert_eq!(g.state.stack[0].controller, p.other());
        let trigger = &g.state.stack[1];
        assert_eq!(trigger.source.unwrap().id, god);
        assert_eq!(
            trigger.return_link.as_ref().unwrap().object,
            g.object_ref(stolen)
        );
        assert_eq!(g.object_view(stolen).owner, p);
        assert_eq!(g.object_view(stolen).zone, Zone::Graveyard);
        let mut reentered = g.clone();
        reentered.move_object(stolen, Zone::Exile);
        reentered.move_object(stolen, Zone::Graveyard);
        settle(&mut reentered);
        assert_eq!(reentered.object_view(stolen).zone, Zone::Graveyard);
        assert_eq!(reentered.state.players[p.other().index()].life, 22);
        pair(&mut g);
        let mut decline = g.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(stolen).zone, Zone::Graveyard);
        owned(&mut g, Action::ChooseOptional { accept: true });
        assert_eq!(g.object_view(stolen).zone, Zone::Battlefield);
        assert_eq!(g.object_view(stolen).controller, p);
        assert_eq!(g.state.players[p.other().index()].life, 20);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, 22);
    }
}

#[test]
fn the_discard_preserves_each_public_permanent_arrival_and_returns_an_aura_without_targeting() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FRONT), (card("Opt"), &DISCARD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.grant_keyword_effects(&[recipient], g.object_ref(recipient), Keywords::HEXPROOF);
    let aura = put(&mut g, p.other(), "Pacifism", Zone::Hand);
    let instant = put(&mut g, p.other(), "Shock", Zone::Hand);
    discard_two(&mut g, p, instant, aura);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(
        g.state.stack[0].return_link.as_ref().unwrap().object,
        g.object_ref(aura)
    );
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.actor(), Some(p));
    let object = g.object_ref(recipient);
    owned(&mut g, Action::ChooseAuraAttachment { object });
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(object));
    assert_eq!(g.object_view(aura).controller, p);
    assert_eq!(g.object_view(aura).owner, p.other());
    assert_eq!(g.object_view(instant).zone, Zone::Graveyard);
}

#[test]
fn a_lost_observer_sees_each_opposing_nontoken_once_and_the_two_returns_are_independent() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FRONT), (card("Opt"), &SWEEP)]);
    let p = Player::P1;
    let mut g = scenario(p.other());
    let god = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    let a = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p.other(), "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    pair(&mut g);
    for id in [god, friendly, a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 2);
    let ids: Vec<_> = g
        .state
        .stack
        .iter()
        .map(|t| t.return_link.as_ref().unwrap().object.card)
        .collect();
    assert!(ids.contains(&a) && ids.contains(&b));
    pair(&mut g);
    owned(&mut g, Action::ChooseOptional { accept: true });
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: false });
    settle(&mut g);
    assert_eq!(g.object_view(ids[1]).controller, p);
    assert_eq!(g.object_view(ids[1]).zone, Zone::Battlefield);
    assert_eq!(g.object_view(ids[0]).zone, Zone::Graveyard);
}

#[test]
fn a_discarded_land_aura_without_an_attachment_never_offers_an_impossible_return() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &FRONT), (card("Opt"), &DISCARD)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let aura = put(&mut g, p.other(), "New Horizons", Zone::Hand);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    discard_two(&mut g, p, aura, spell);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
}

#[test]
fn a_replaced_sacrifice_or_public_discard_triggers_but_exile_is_never_a_return_source() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &FRONT),
        (Card::GrizzlyBears, &VICTIM),
        (card("Opt"), &DISCARD),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    put(&mut g, p, "Rest in Peace", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    act(&mut g, Action::Pass);
    act(&mut g, activate(enemy, 0));
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack[1].return_link.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    let land = put(&mut g, p.other(), "Island", Zone::Hand);
    let spell = put(&mut g, p.other(), "Shock", Zone::Hand);
    discard_two(&mut g, p, land, spell);
    assert_eq!(g.state.stack.len(), 1);
    assert!(g.state.stack[0].return_link.is_none());
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
}

#[test]
fn the_lanterns_target_chooses_a_nonland_sacrifice_any_discard_or_life_loss_and_can_be_its_controller()
 {
    let _rules = fixture_rules::activate(&[(card("Short Bow"), &BACK)]);
    let p = Player::P0;
    for target in [p, p.other()] {
        let mut g = scenario(p);
        let light = put(&mut g, p, "Short Bow", Zone::Battlefield);
        let land = put(&mut g, target, "Island", Zone::Battlefield);
        let creature = put(&mut g, target, "Bear Cub", Zone::Battlefield);
        let hand = put(&mut g, target, "Forest", Zone::Hand);
        lantern(&mut g, light, target);
        assert_eq!(g.actor(), Some(target));
        assert!(g.observe(target.other()).effect_choice.is_none());
        assert!(
            !g.observe(target.other())
                .objects
                .iter()
                .any(|o| o.id == hand)
        );
        let invalid = g.object_ref(land);
        reject(&mut g, Action::Sacrifice { object: invalid });
        let mut discard = g.clone();
        owned(&mut discard, Action::Discard { card: hand });
        assert_eq!(discard.object_view(hand).zone, Zone::Graveyard);
        assert_eq!(discard.state.players[target.index()].life, 20);
        let mut decline = g.clone();
        decline.state.players[target.index()].life = 1;
        owned(&mut decline, Action::DeclineEffectPayment);
        assert!(decline.outcome().is_some());
        let paid = g.object_ref(creature);
        owned(&mut g, Action::Sacrifice { object: paid });
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert!(g.object_view(light).tapped);
        assert_eq!(g.state.players[target.index()].life, 20);
        if g.actor() != Some(p) {
            act(&mut g, Action::Pass)
        }
        act(&mut g, activate(light, 1));
        pay(&mut g);
        settle(&mut g);
        assert!(!g.object_view(light).tapped);
        lantern(&mut g, light, target);
        act(&mut g, Action::DeclineEffectPayment);
        assert_eq!(g.state.players[target.index()].life, 17);
    }
}
