use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ATTACKER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ConniveScaled {
            subject: Subject::Source,
            amount: AmountValue::Stat(StatValue::AttackingCreatures),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn connive_indexes_prior_replacement_sources_once() {
    use rustmage_core::cards::authored::CardExtras;
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(
                0,
                ReplacementSpec::ConniveDraw,
            )],
        }],
        extras: &CardExtras {
            replacement_effects: &[ReplacementSpec::ConniveDraw],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Hill Giant").unwrap(), &ATTACKER),
        (Card::from_name("Grizzly Bears").unwrap(), &PROVIDER),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let mut effects = Vec::new();
    for _ in 0..32 {
        put(&mut g, p, "Forest", Zone::Library);
        let id = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        effects.push(Action::ChooseReplacement {
            source: g.object_ref(id),
            ability: 0,
        });
    }
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    for a in effects.iter().take(16) {
        act(&mut g, a.clone());
    }
    Game::take_relation_reads();
    let actions = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::ChooseReplacement { .. }))
        .collect::<Vec<_>>();
    let reads = Game::take_relation_reads();
    assert_eq!(actions, effects[16..]);
    assert!(reads <= 2 * effects.len(), "{reads} source comparisons");
    reject(&mut g, effects[1].clone());
    let before = g.snapshot();
    act(&mut g, actions[1].clone());
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 17);
    g.restore(&before).unwrap();
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 16);
}

#[test]
fn connive_amount_counts_live_attackers_then_draws_before_one_discard_batch() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ATTACKER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    let land = put(&mut game, player, "Mountain", Zone::Hand);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::Attack { card: other });
    act(&mut game, Action::FinishAttackers);

    let mut fewer_attackers = game.clone();
    let removed = fewer_attackers.object_ref(other);
    fewer_attackers.remove_from_combat(other, removed);
    act(&mut fewer_attackers, Action::Pass);
    act(&mut fewer_attackers, Action::Pass);
    assert_eq!(
        fewer_attackers.state.players[player.index()].cards_drawn_this_turn,
        1
    );
    act(&mut fewer_attackers, Action::Discard { card: land });
    settle(&mut fewer_attackers);
    assert_eq!(
        fewer_attackers.counter_count(source, CounterKind::PlusOne),
        0
    );

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Discard { card: spell });
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: land });
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 1);
}
