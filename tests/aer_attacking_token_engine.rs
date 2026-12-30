//! A tapped attacking token followed by a counterable combat-step deadline.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const CREATOR: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokensThenCleanup {
                token: Card::from_catalogue_id(6072),
                amount: AmountValue::Fixed(1),
                attacking: true,
                cleanup: temporary_tokens::TokenCleanup::EndCombatExile { ability: 1 },
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileDelayedBattlefieldObjects],
        },
    ],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn reach(game: &mut Game, condition: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if condition(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishBlockers | Action::PutTrigger { .. }
            )
        });
    }
    panic!("unreached combat state: {:?}", game.state.pending);
}

#[test]
fn attacking_token_exiles_at_end_of_combat_after_its_creator_leaves() {
    let attacker = Card::from_name("Fervent Champion").unwrap();
    let _rules = fixture_rules::activate(&[(attacker, &CREATOR)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, attacker, Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let walker = put(&mut game, Q, "Gideon of the Trials", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let island = put(&mut game, Q, "Island", Zone::Battlefield);
    let spare = [
        put(&mut game, Q, "Island", Zone::Battlefield),
        put(&mut game, Q, "Island", Zone::Battlefield),
    ];
    let bounce = put(&mut game, Q, "Unsummon", Zone::Hand);
    let counter = put(&mut game, Q, "Tale's End", Zone::Hand);
    put(&mut game, P, "Cruel Celebrant", Zone::Battlefield);

    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    let defender = CombatDefender::Planeswalker(game.object_ref(walker));
    act(&mut game, Action::ChooseEntryAttackingDefender { defender });
    let token = game.controlled_token_ids(P).next().unwrap();
    assert!(game.object_view(token).tapped);
    assert!(game.object_view(token).is_legendary());
    assert_eq!(game.declared_attackers_this_turn(P), 1);
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attack| attack.card == token && attack.defender == Some(defender))
    );
    assert!(
        game.state
            .attackers
            .iter()
            .any(|attack| attack.card == source
                && attack.defender == Some(CombatDefender::Player(Q)))
    );

    act(&mut game, Action::Pass);
    act(&mut game, Action::TapMana { card: island });
    cast(&mut game, bounce, Some(Target::Card(source)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    reach(&mut game, |game| {
        game.state.step == Step::EndCombat && !game.state.stack.is_empty()
    });
    assert_eq!(game.object_view(walker).counters.loyalty, 2);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        source_ref
    );
    assert!(game.on_battlefield(token));
    let delayed = game.state.stack.last().unwrap().id;

    let mut countered = game.clone();
    act(&mut countered, Action::Pass);
    for card in spare {
        act(&mut countered, Action::TapMana { card });
    }
    cast(&mut countered, counter, Some(Target::Stack(delayed)));
    settle(&mut countered);
    assert!(countered.on_battlefield(token));

    pass_pair(&mut game);
    assert!(!game.on_battlefield(token));
    assert_eq!(
        game.observe(P).creatures_died_this_turn,
        0,
        "exile is not a sacrifice"
    );
    assert_eq!(game.state.players[Q.index()].life, 20);
}

#[test]
fn combat_cleanup_does_not_exile_a_preexisting_token_of_the_same_name() {
    let attacker = Card::from_name("Fervent Champion").unwrap();
    let _rules = fixture_rules::activate(&[(attacker, &CREATOR)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, attacker, Zone::Battlefield);
    let previous = spawn(
        &mut game,
        P,
        Card::from_catalogue_id(6072),
        Zone::Battlefield,
    );
    let old = game.object_ref(previous);
    let name = game.object_view(previous).name;
    reach(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    let keep = Action::KeepLegend { object: old };
    assert!(game.legal_actions().contains(&keep));
    act(&mut game, keep);
    assert_eq!(
        game.controlled_token_ids(P).collect::<Vec<_>>(),
        vec![previous]
    );
    reach(&mut game, |game| {
        game.state.step == Step::EndCombat && !game.state.stack.is_empty()
    });
    pass_pair(&mut game);
    assert!(game.on_battlefield(previous));
    assert_eq!(game.object_ref(previous), old);
    assert_eq!(game.object_view(previous).name, name);
}
