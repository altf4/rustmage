use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const SAVE: StaticAbilityGroup = StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::TransformOnLethalLifeLoss { life: 3 }],
};
const FRONT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[SAVE],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SINGLE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[SAVE],
    ..CardRules::EMPTY
};
const LOSS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::LoseLife(
            PlayerSet::Opponent,
            AmountValue::Fixed(8),
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn lethal_loss_choices_follow_exact_sources_and_remaining_doublers() {
    let (active, who) = (Player::P0, Player::P1);
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let rules = fixture_rules::activate(&[(front, &FRONT), (Card::Divination, &LOSS)]);
    rules.pair_faces(front, back);
    let mut g = scenario(active);
    let angel = spawn(&mut g, who, front, Zone::Battlefield);
    let second = spawn(&mut g, who, front, Zone::Battlefield);
    let spell = spawn(&mut g, active, Card::Divination, Zone::Hand);
    g.state.players[who.index()].life = 6;
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(
        g.state.pending,
        Pending::LifeLossReplacement { player: who }
    );
    assert!(g.observe(active).life_loss_replacement_choice.is_none());
    assert_eq!(
        g.observe(who)
            .life_loss_replacement_choice
            .unwrap()
            .effects
            .len(),
        2
    );
    let stale = ObjectRef {
        card: second,
        generation: g.object_ref(second).generation + 1,
    };
    reject(
        &mut g,
        Action::ChooseReplacement {
            source: stale,
            ability: 0,
        },
    );
    let action = Action::ChooseReplacement {
        source: g.object_ref(second),
        ability: 0,
    };
    let snap = g.snapshot();
    let mut index = g.clone();
    let slot = g.legal_actions().iter().position(|a| a == &action).unwrap();
    index.apply_index(who, index.revision(), slot).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), index.snapshot());
    assert_eq!(g.object_view(angel).card, front);
    assert_eq!(g.object_view(second).card, back);
    assert_eq!(g.state.players[who.index()].life, 3);
    g.restore(&snap).unwrap();
    let choice = Action::ChooseReplacement {
        source: g.object_ref(angel),
        ability: 0,
    };
    act(&mut g, choice);
    assert_eq!(g.object_view(angel).card, back);
    assert_eq!(g.object_view(second).card, front);

    let mut g = scenario(active);
    let angel = spawn(&mut g, who, front, Zone::Battlefield);
    let double = put(&mut g, active, "Bloodletter of Aclazotz", Zone::Battlefield);
    let spell = spawn(&mut g, active, Card::Divination, Zone::Hand);
    g.state.players[who.index()].life = 6;
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let mut doubled_first = g.clone();
    let action = Action::ChooseReplacement {
        source: g.object_ref(double),
        ability: 0,
    };
    act(&mut doubled_first, action);
    assert_eq!(doubled_first.state.players[who.index()].life, 3);
    let action = Action::ChooseReplacement {
        source: g.object_ref(angel),
        ability: 0,
    };
    act(&mut g, action);
    assert_eq!(g.state.players[who.index()].life, 0);
    assert_eq!(g.outcome(), Some(Outcome::Winner(active)));
}

#[test]
fn a_failed_transform_loses_immediately_unless_prohibited_and_a_real_payment_can_gain() {
    let who = Player::P0;
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let single = Card::from_name("Hill Giant").unwrap();
    let rules = fixture_rules::activate(&[(front, &FRONT), (single, &SINGLE)]);
    rules.pair_faces(front, back);
    for protected in [false, true] {
        let mut g = scenario(who);
        spawn(&mut g, who, single, Zone::Battlefield);
        if protected {
            put(&mut g, who, "Herald of Eternal Dawn", Zone::Battlefield);
        }
        g.state.players[who.index()].life = 1;
        g.lose_life(who, 4);
        assert_eq!(g.state.players[who.index()].life, 3);
        assert_eq!(
            g.outcome(),
            (!protected).then_some(Outcome::Winner(who.other()))
        );
    }
    let mut g = scenario(who);
    let angel = spawn(&mut g, who, front, Zone::Battlefield);
    g.state.players[who.index()].life = 2;
    let pool = put(&mut g, who, "Breeding Pool", Zone::Hand);
    act(&mut g, Action::PlayLand { card: pool });
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseEntryLife { pay: false });
    assert!(decline.object_view(pool).tapped);
    assert_eq!(decline.object_view(angel).card, front);
    act(&mut g, Action::ChooseEntryLife { pay: true });
    assert!(!g.object_view(pool).tapped);
    assert_eq!(g.object_view(angel).card, back);
    assert_eq!(g.state.players[who.index()].life, 3);
    assert_eq!(g.state.players[who.index()].life_gained_this_turn, 1);
    assert_eq!(g.state.players[who.index()].life_lost_this_turn, 0);
}

#[test]
fn lethal_life_replacement_considers_the_results_of_the_whole_damage_batch() {
    let who = Player::P0;
    let (front, back) = (Card::GrizzlyBears, Card::from_name("Goblin Piker").unwrap());
    let rules = fixture_rules::activate(&[(front, &FRONT)]);
    rules.pair_faces(front, back);
    let mut g = scenario(who);
    let angel = spawn(&mut g, who, front, Zone::Battlefield);
    let other = put(&mut g, who.other(), "Hill Giant", Zone::Battlefield);
    let lifelink = put(&mut g, who, "Healer's Hawk", Zone::Battlefield);
    g.state.players[who.index()].life = 2;
    let mut events = [
        DamageEvent {
            source: g.damage_source(other),
            target: Target::Player(who),
            amount: 3,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source: g.damage_source(lifelink),
            target: Target::Player(who.other()),
            amount: 2,
            combat: true,
            preventable: true,
        },
    ];
    let mut lethal = g.clone();
    g.apply_damage_batch(&events);
    assert_eq!(g.state.players[who.index()].life, 1);
    assert_eq!(g.object_view(angel).card, front);
    events[0].amount = 5;
    lethal.apply_damage_batch(&events);
    assert_eq!(lethal.state.players[who.index()].life, 3);
    assert_eq!(lethal.object_view(angel).card, back);
    assert_eq!(lethal.state.players[who.index()].life_gained_this_turn, 2);
    assert_eq!(lethal.state.players[who.index()].life_lost_this_turn, 1);
}
