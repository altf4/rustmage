use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const NINJA: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::ninjutsu(ManaCost {
        generic: 2,
        colored: [0, 2, 0, 0, 0, 0],
    })],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEntersFromYourHand,
            guard: StepGuard::Expression {
                value: StatValue::SourceAttacking,
                minimum: Some(1),
                maximum: None,
            },
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: -1,
                other: true,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[Instruction::CreateTargetCopyTappedAttacking],
    }],
    ..CardRules::EMPTY
};
fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
#[test]
fn hand_entry_requires_attacking_at_both_times_and_the_permanent_copy_chooses_its_defender() {
    let p = Player::P0;
    let card = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(card, &NINJA)]);
    let mut g = scenario(p);
    let ninja = spawn(&mut g, p, card, Zone::Hand);
    let bounced = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let donor = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let waiting = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let siege = put(&mut g, p, "@fixture/siege-front", Zone::Battlefield);
    let battle = g.object_ref(siege);
    g.set_battle_protector(battle, p.other());
    g.add_counter(siege, CounterKind::Defense, 8);
    let mut ordinary = g.clone();
    cast(&mut ordinary, ninja, None);
    settle(&mut ordinary);
    let mut from_hand = g.clone();
    let movement = from_hand.entry_move(ninja, Zone::Battlefield, false);
    from_hand.stage_entries(vec![movement], None);
    assert!(from_hand.state.stack.is_empty() && from_hand.state.pending_triggers.is_empty());
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for id in [bounced, donor] {
        act(&mut g, Action::Attack { card: id });
    }
    act(&mut g, Action::FinishAttackers);
    pass_pair(&mut g);
    act(&mut g, Action::FinishBlockers);
    g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 2];
    act(
        &mut g,
        Action::AnnounceActivate {
            card: ninja,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = g.object_ref(bounced);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    pass_pair(&mut g);
    for id in [ninja, waiting] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(donor),
        },
    );
    let mut removed = g.clone();
    removed.move_object(ninja, Zone::Exile);
    settle(&mut removed);
    assert!(
        !removed
            .state
            .objects
            .iter()
            .any(|o| o.is_token() && o.zone == Zone::Battlefield)
    );
    pass_pair(&mut g);
    let saved = g.snapshot();
    let choose = Action::ChooseEntryAttackingDefender {
        defender: CombatDefender::Battle(battle),
    };
    let i = g.legal_actions().iter().position(|a| *a == choose).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), i).unwrap();
    act(&mut g, choose);
    assert_eq!(g.snapshot(), indexed.snapshot());
    let token = g
        .state
        .objects
        .iter()
        .enumerate()
        .find(|(_, o)| o.is_token() && o.zone == Zone::Battlefield)
        .unwrap()
        .0 as CardId;
    assert_eq!(g.object_view(token).card, Card::HillGiant);
    assert!(g.object_view(token).tapped);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == token && a.defender == Some(CombatDefender::Battle(battle)))
    );
    assert!(
        g.state
            .attackers
            .iter()
            .any(|a| a.card == ninja && a.defender == Some(CombatDefender::Player(p.other())))
    );
    indexed.restore(&saved).unwrap();
    act(
        &mut indexed,
        Action::ChooseEntryAttackingDefender {
            defender: CombatDefender::Player(p.other()),
        },
    );
    g.state.step = Step::End;
    g.state.pending = Pending::Priority;
    let turn = g.state.turn;
    for _ in 0..12 {
        if g.state.turn != turn {
            break;
        }
        act(&mut g, Action::Pass);
    }
    assert!(g.on_battlefield(token));
    assert_ne!(g.state.turn, turn);
}
