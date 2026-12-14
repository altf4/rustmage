use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const PLAYER: TargetRule = TargetRule::Player {
    opponent_only: false,
};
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
