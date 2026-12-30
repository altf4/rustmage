use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PAIR: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackWith {
            filter: AttackerFilter::Any,
            minimum: 2,
            exact: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(2)],
    }],
    ..CardRules::EMPTY
};
const COMPANION: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksWithOneCompanion,
        targets: TargetPlan::NONE,
        program: &[Instruction::SetBaseStats {
            subject: Subject::Entering,
            power: Some(4),
            toughness: Some(3),
        }],
    }],
    ..CardRules::EMPTY
};

fn declare(game: &mut Game, cards: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn one_declaration_event_counts_exactly_two_regardless_of_observer_attacking() {
    let observer = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &PAIR)]);
    let p = Player::P1;
    let mut root = scenario(p);
    spawn(&mut root, p, observer, Zone::Battlefield);
    spawn(&mut root, p.other(), observer, Zone::Battlefield);
    let attackers = ["Hill Giant", "Grizzly Bears", "Bear Cub"]
        .map(|n| put(&mut root, p, n, Zone::Battlefield));
    for count in 0..=3 {
        let mut game = root.clone();
        declare(&mut game, &attackers[..count]);
        assert_eq!(game.state.stack.len(), usize::from(count == 2));
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            if count == 2 { 22 } else { 20 }
        );
        assert_eq!(game.state.players[p.other().index()].life, 20);
    }
}

#[test]
fn only_an_attacking_source_and_its_exact_companion_receive_the_puppeteer_event() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &COMPANION)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let [source, companion, third] = ["Grizzly Bears", "Bear Cub", "Hill Giant"]
        .map(|n| put(&mut root, p, n, Zone::Battlefield));
    for bad in [
        &[source][..],
        &[companion, third],
        &[source, companion, third],
    ] {
        let mut game = root.clone();
        declare(&mut game, bad);
        assert!(game.state.stack.is_empty());
    }
    for pair in [[source, companion], [companion, source]] {
        let mut game = root.clone();
        declare(&mut game, &pair);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(
            game.state.stack[0].entering_object,
            Some(game.object_ref(companion))
        );
        let mut returned = game.clone();
        returned.move_object(companion, Zone::Hand);
        returned.move_object(companion, Zone::Battlefield);
        settle(&mut returned);
        assert_eq!(returned.object_view(companion).power, 2);
        game.move_object(source, Zone::Hand);
        settle(&mut game);
        assert_eq!(
            (
                game.object_view(companion).power,
                game.object_view(companion).toughness
            ),
            (4, 3)
        );
    }
}
