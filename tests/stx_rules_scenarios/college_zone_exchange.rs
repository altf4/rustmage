use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const EXCHANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExchangeHandAndGraveyard,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
const WATCH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CardsLeaveGraveyard,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn entire_owned_zones_exchange_simultaneously_including_either_empty_side_without_drawing_or_discarding()
 {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &EXCHANGE), (Card::GrizzlyBears, &WATCH)]);
    let p = Player::P1;
    for (h, y) in [(2, 3), (0, 2), (3, 0), (0, 0)] {
        let mut g = scenario(p);
        spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let other_hand = put(&mut g, p.other(), "Swamp", Zone::Hand);
        let other_yard = put(&mut g, p.other(), "Mountain", Zone::Graveyard);
        let hand: Vec<_> = (0..h)
            .map(|_| put(&mut g, p, "Island", Zone::Hand))
            .collect();
        let yard: Vec<_> = (0..y)
            .map(|_| put(&mut g, p, "Hill Giant", Zone::Graveyard))
            .collect();
        let before = hand
            .iter()
            .chain(&yard)
            .map(|&id| g.object_ref(id))
            .collect::<Vec<_>>();
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        cast(&mut g, spell, None);
        let saved = g.snapshot();
        let mut branch = g.clone();
        if h + y > 0 {
            let answer = put(&mut branch, p.other(), "Negate", Zone::Hand);
            act(&mut branch, Action::Pass);
            cast(&mut branch, answer, Some(Target::Spell(spell)));
            settle(&mut branch);
            assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
            assert!(
                hand.iter()
                    .all(|&id| branch.object_view(id).zone == Zone::Hand)
            );
            assert!(
                yard.iter()
                    .all(|&id| branch.object_view(id).zone == Zone::Graveyard)
            );
        }
        settle(&mut g);
        for &id in &hand {
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        for &id in &yard {
            assert_eq!(g.object_view(id).zone, Zone::Hand);
            assert!(g.observe(p.other()).objects.iter().any(|o| o.id == id));
        }
        assert!(before.into_iter().all(|old| g.object_ref(old.card) != old));
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        assert_eq!(g.object_view(other_hand).zone, Zone::Hand);
        assert_eq!(g.object_view(other_yard).zone, Zone::Graveyard);
        let player = &g.state.players[p.index()];
        assert_eq!(player.cards_discarded_this_turn, 0);
        assert_eq!(player.cards_drawn_this_turn, 0);
        assert_eq!(player.life, 20 + if y == 0 { 0 } else { 1 });
        branch.restore(&saved).unwrap();
        settle(&mut branch);
        assert_eq!(g.snapshot(), branch.snapshot());
    }
}

#[test]
fn a_graveyard_replacement_changes_the_outgoing_hand_destination_while_the_other_half_still_moves()
{
    let p = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &EXCHANGE)]);
    let mut g = scenario(p);
    let old = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let incoming = put(&mut g, p, "Llanowar Elves", Zone::Graveyard);
    let outgoing = put(&mut g, p, "Island", Zone::Hand);
    let exchange = put(&mut g, p, "Opt", Zone::Hand);
    let rip = put(&mut g, p, "Rest in Peace", Zone::Hand);
    cast(&mut g, rip, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(g.on_battlefield(rip));
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
    cast(&mut g, exchange, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(outgoing).zone, Zone::Exile);
    assert_eq!(g.object_view(exchange).zone, Zone::Exile);
    for id in [old, incoming] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert_eq!(g.state.players[p.index()].cards_discarded_this_turn, 0);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    settle(&mut g);
    for id in [old, incoming] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
}
