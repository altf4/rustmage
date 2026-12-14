use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAYER: TargetRule = TargetRule::Player {
    opponent_only: false,
};
const DINOSAUR: Card = Card::from_catalogue_id(5570);
const POWER_GAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(PLAYER),
            TargetSpec::one(PLAYER),
        ]),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 2,
            },
            Instruction::SelectGroup(1),
            Instruction::GainLifeScaled(
                PlayerSet::Targeted,
                AmountValue::TargetPlayerGreatestCreaturePower,
            ),
            Instruction::SelectGroup(2),
            Instruction::LoseLife(PlayerSet::Targeted, 1),
        ],
    ),
    ..CardRules::EMPTY
};
const HAND_SIZED_TOKEN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(PLAYER), TargetSpec::one(PLAYER)]),
        &[
            Instruction::Draw(PlayerSet::Targeted, 2),
            Instruction::SelectGroup(1),
            Instruction::CreateSizedTokenForTargetPlayer {
                token: DINOSAUR,
                size: AmountValue::TargetPlayerHandSize,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn targeted_power_follows_the_selected_player_and_live_creature_stats() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &POWER_GAIN)]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let caster_creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[caster_creature as usize].growth.power = 7;
    let chosen = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let empty_power = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.state.objects[empty_power as usize].growth.power = -3;
    put(&mut game, opponent, "Gigantosaurus", Zone::Hand);
    let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[
            Target::Card(chosen),
            Target::Player(opponent),
            Target::Player(player),
        ],
    );

    let life = |game: &Game, seat: Player| game.state.players[seat.index()].life;
    let mut removed = game.clone();
    removed.move_object(chosen, Zone::Exile);
    settle(&mut removed);
    assert_eq!(life(&removed, opponent), 20);
    assert_eq!(life(&removed, player), 19);

    let mut untargetable = game.clone();
    put(
        &mut untargetable,
        opponent,
        "Crystal Barricade",
        Zone::Battlefield,
    );
    settle(&mut untargetable);
    assert_eq!(life(&untargetable, opponent), 20);
    assert_eq!(life(&untargetable, player), 19);
    assert_eq!(stats(&untargetable, chosen), (5, 5));

    settle(&mut game);
    assert_eq!(life(&game, opponent), 25);
    assert_eq!(life(&game, player), 19);
    assert_eq!(stats(&game, chosen), (5, 5));
}

#[test]
fn targeted_sized_token_belongs_to_its_chosen_player_and_retains_its_sampled_size() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &HAND_SIZED_TOKEN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    for _ in 0..3 {
        put(&mut game, player, "Forest", Zone::Hand);
    }
    let hand = [
        put(&mut game, opponent, "Grizzly Bears", Zone::Hand),
        put(&mut game, opponent, "Forest", Zone::Hand),
    ];
    let source = spawn(&mut game, player, Card::Shock, Zone::Hand);
    announce(
        &mut game,
        source,
        &[Target::Player(player), Target::Player(opponent)],
    );

    let mut illegal = game.clone();
    put(
        &mut illegal,
        opponent,
        "Crystal Barricade",
        Zone::Battlefield,
    );
    settle(&mut illegal);
    assert_eq!(
        illegal.state.players[player.index()].cards_drawn_this_turn,
        2
    );
    assert_eq!(illegal.controlled_token_ids(opponent).count(), 0);
    assert_eq!(illegal.controlled_token_ids(player).count(), 0);

    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
    let token = game.controlled_token_ids(opponent).next().unwrap();
    let object = game.object_view(token);
    assert_eq!(
        (object.card, object.owner, object.controller),
        (DINOSAUR, opponent, opponent)
    );
    assert_eq!(stats(&game, token), (2, 2));
    for card in hand {
        game.move_object(card, Zone::Graveyard);
    }
    assert_eq!(stats(&game, token), (2, 2));
}
