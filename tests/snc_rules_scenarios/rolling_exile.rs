//! A successful duration exile releases only the earlier cohort for its exact source.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ROLLING_EXILE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::OtherThanSource,
            },
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::ExileUntilSourceLeaves(ExileFollowUp::RememberPrior),
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    }],
    ..CardRules::EMPTY
};

fn choose_target(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn begin_attack_trigger(game: &mut Game, source: CardId) {
    game.state.objects[source as usize].summoning_sick = false;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
}

#[test]
fn a_new_exact_exile_releases_the_old_card_to_its_owner() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &ROLLING_EXILE)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.record_control(game.object_ref(first), player, None);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    choose_target(&mut game, first);
    settle(&mut game);
    let first_exiled = game.object_ref(first);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    begin_attack_trigger(&mut game, source);

    let mut declined = game.clone();
    act(&mut declined, Action::FinishTargets);
    settle(&mut declined);
    assert_eq!(declined.object_ref(first), first_exiled);
    assert_eq!(declined.object_view(first).zone, Zone::Exile);

    let mut stale = game.clone();
    choose_target(&mut stale, second);
    stale.move_object(second, Zone::Exile);
    stale.move_object(second, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_ref(first), first_exiled);
    assert_eq!(stale.object_view(first).zone, Zone::Exile);

    let mut source_gone = game.clone();
    choose_target(&mut source_gone, second);
    source_gone.move_object(source, Zone::Graveyard);
    settle(&mut source_gone);
    assert_eq!(source_gone.object_view(first).zone, Zone::Battlefield);
    assert_eq!(source_gone.object_view(second).zone, Zone::Battlefield);

    choose_target(&mut game, second);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(first).controller, opponent);
    assert_ne!(game.object_ref(first), first_exiled);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
    assert_eq!(
        game.observe(player).exile_links[0].exiled,
        game.object_ref(second)
    );

    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert!(game.observe(player).exile_links.is_empty());
}

#[test]
fn a_token_is_a_successful_exile_even_when_it_cannot_return() {
    let _fixture = fixture_rules::activate(&[(Card::GrizzlyBears, &ROLLING_EXILE)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let token = spawn(
        &mut game,
        opponent,
        Card::from_catalogue_id(5324),
        Zone::Battlefield,
    );
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    choose_target(&mut game, first);
    settle(&mut game);

    begin_attack_trigger(&mut game, source);
    choose_target(&mut game, token);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_ne!(game.object_view(token).zone, Zone::Battlefield);
    game.move_object(source, Zone::Graveyard);
    assert_ne!(game.object_view(token).zone, Zone::Battlefield);
}
