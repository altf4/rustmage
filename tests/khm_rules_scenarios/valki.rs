//! The two faces link exact exiled cards to different objects and abilities.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const HOST: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::RevealOpponentHandExileUntilSourceLeaves { kinds: 1 }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ActivationX,
            Instruction::CopyLinkedExiledCreatureAtChosenX,
        ],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn reach(g: &mut Game, until: impl Fn(&Game) -> bool) {
    for _ in 0..96 {
        if until(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("the expected game state was not reached");
}

fn activate(id: CardId, slot: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability: slot,
        counter_payment: Counters::default(),
    }
}

fn activate_x(g: &mut Game, source: CardId, value: u32) {
    act(g, activate(source, 0));
    act(g, Action::ChooseX { value });
    pay(g);
}

fn choose_hand(g: &mut Game, id: CardId) {
    let object = Some(g.object_ref(id));
    act(g, Action::ChooseHandCard { object });
}

fn choose_exile(g: &mut Game, id: CardId) {
    let object = g.object_ref(id);
    act(g, Action::ChooseLinkedExile { object });
}

#[test]
fn a_departed_host_still_reveals_the_hand_and_a_phased_host_holds_its_card() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let host = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    let phase = put(&mut g, p, "Slip Out the Back", Zone::Hand);
    let bear = put(&mut g, q, "Bear Cub", Zone::Hand);
    let land = put(&mut g, q, "Island", Zone::Hand);
    cast(&mut g, host, None);
    reach(&mut g, |g| {
        g.on_battlefield(host) && g.state.pending == Pending::Priority && !g.state.stack.is_empty()
    });
    let mut gone = g.clone();
    cast(&mut gone, bounce, Some(Target::Card(host)));
    settle(&mut gone);
    assert_eq!(gone.object_view(host).zone, Zone::Hand);
    for id in [bear, land] {
        assert_eq!(gone.object_view(id).zone, Zone::Hand);
        assert!(gone.observe(p).known_hand.contains(&gone.object_ref(id)));
    }
    cast(&mut g, phase, Some(Target::Card(host)));
    reach(&mut g, |g| g.observe(p).hand_choice.is_some());
    assert_eq!(g.object_view(host).zone, Zone::PhasedOut);
    assert_eq!(
        g.observe(p).hand_choice.unwrap().candidates,
        [g.object_ref(bear)]
    );
    let wrong = Some(g.object_ref(land));
    reject(&mut g, Action::ChooseHandCard { object: wrong });
    choose_hand(&mut g, bear);
    assert_eq!(g.object_view(bear).zone, Zone::Exile);
    reach(&mut g, |g| {
        g.on_battlefield(host) && g.state.active == p && g.state.step == Step::Main1
    });
    let mana = put(&mut g, p, "Island", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: mana });
    cast(&mut g, bounce, Some(Target::Card(host)));
    settle(&mut g);
    assert_eq!(g.object_view(bear).zone, Zone::Hand);
}

#[test]
fn doubled_hand_exiles_are_chosen_on_resolution_and_stacked_x_abilities_keep_their_original_links()
{
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HOST)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    put(
        &mut g,
        p,
        "Elesh Norn, Mother of Machines",
        Zone::Battlefield,
    );
    let host = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let a = put(&mut g, q, "Bear Cub", Zone::Hand);
    let b = put(&mut g, q, "Stormchaser Drake", Zone::Hand);
    let other = put(&mut g, q, "Divination", Zone::Hand);
    let unlinked = put(&mut g, q, "Bear Cub", Zone::Exile);
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, host, None);
    reach(&mut g, |g| g.observe(p).hand_choice.is_some());
    assert!(g.observe(p).known_hand.contains(&g.object_ref(other)));
    assert!(!g.observe(p).hand_choice.unwrap().optional);
    reject(&mut g, Action::ChooseHandCard { object: None });
    let invalid = Some(g.object_ref(other));
    reject(&mut g, Action::ChooseHandCard { object: invalid });
    choose_hand(&mut g, a);
    reach(&mut g, |g| g.observe(p).hand_choice.is_some());
    choose_hand(&mut g, b);
    settle(&mut g);
    activate_x(&mut g, host, 1);
    settle(&mut g);
    assert_eq!(g.object_view(host).card, Card::GrizzlyBears);
    activate_x(&mut g, host, 2);
    activate_x(&mut g, host, 2);
    assert_eq!(g.state.stack.len(), 2);
    assert!(
        g.state
            .stack
            .iter()
            .all(|s| s.x == Some(2) && s.targets.is_empty())
    );
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::LinkedExile { .. })
    });
    let invalid = g.object_ref(unlinked);
    reject(&mut g, Action::ChooseLinkedExile { object: invalid });
    reject(&mut g, Action::ChooseOptional { accept: false });
    let saved = g.snapshot();
    let choice = Action::ChooseLinkedExile {
        object: g.object_ref(a),
    };
    let rev = g.revision();
    let i = g.legal_actions().iter().position(|a| *a == choice).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, rev, i).unwrap();
    act(&mut g, choice);
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert_eq!(g.object_view(host).card, g.object_view(a).card);
    reject(&mut g, activate(host, 0));
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::LinkedExile { .. })
    });
    choose_exile(&mut g, b);
    settle(&mut g);
    assert!(g.object_view(host).keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&g, host), (2, 1));
    assert_eq!(g.object_view(a).zone, Zone::Exile);
    assert_eq!(g.object_view(b).zone, Zone::Exile);
    let old_host = g.object_ref(host);
    cast(&mut g, bounce, Some(Target::Card(host)));
    settle(&mut g);
    assert_ne!(g.object_ref(host), old_host);
    assert_eq!(g.object_view(host).card, Card::GrizzlyBears);
    assert_eq!(g.object_view(a).zone, Zone::Hand);
    assert_eq!(g.object_view(b).zone, Zone::Hand);
    assert_eq!(g.object_view(unlinked).zone, Zone::Exile);
    indexed.restore(&saved).unwrap();
    choose_exile(&mut indexed, b);
    assert!(
        indexed
            .object_view(host)
            .keywords
            .contains(Keywords::FLYING)
    );
}
