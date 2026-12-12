use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const REPLACEMENT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileCreatureDamagedByController),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const PINGER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost::ZERO,
        targets: one(TargetRule::Creature),
        program: &[Instruction::Damage(1)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn ping(game: &mut Game, source: CardId, creature: CardId) {
    let controller = game.object_view(source).controller;
    if game.actor() != Some(controller) {
        act(game, Action::Pass);
    }
    act(
        game,
        Action::Activate {
            card: source,
            ability: 0,
            target: Some(Target::Card(creature)),
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    settle(game);
}

fn kill(game: &mut Game, player: Player, target: CardId) {
    let spell = put(game, player, "Murder", Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    settle(game);
}

#[test]
fn ability_uses_controller_at_damage_time_then_current_provider_and_exact_dying_incarnation() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &REPLACEMENT),
        (Card::LlanowarElves, &PINGER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let untouched = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        ping(&mut game, source, target);
        let source_ref = game.object_ref(source);
        game.change_controller(source_ref, player.other());
        ping(&mut game, source, untouched);
        let grant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, grant, None);
        settle(&mut game);
        let snapshot = game.snapshot();
        assert_eq!(
            game.observe(player)
                .permanent_damage_history
                .iter()
                .find(|row| row.recipient == game.object_ref(target))
                .unwrap()
                .source_controllers,
            1 << player.index()
        );
        let world = FundingState::from_game(
            &game,
            &FundingGoal {
                actor: player,
                required: [0; 6],
                generic: 0,
                reserve: None,
                source: None,
            },
        );
        let refs = [grant, target, untouched].map(|id| game.object_ref(id));
        assert!(world.cost_departures(&refs, Zone::Graveyard, &mut |next| {
            assert_eq!(next.object(grant).zone, Zone::Graveyard);
            assert_eq!(next.object(target).zone, Zone::Exile);
            assert_eq!(next.object(untouched).zone, Zone::Graveyard);
            true
        }));
        let wrath = put(&mut game, player, "Day of Judgment", Zone::Hand);
        cast(&mut game, wrath, None);
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, Zone::Exile);
        assert_eq!(game.object_view(untouched).zone, Zone::Graveyard);
        assert_eq!(game.object_view(grant).zone, Zone::Graveyard);

        game.restore(&snapshot).unwrap();
        game.change_controller(game.object_ref(grant), player.other());
        kill(&mut game, player, target);
        kill(&mut game, player, untouched);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        assert_eq!(game.object_view(untouched).zone, Zone::Exile);

        game.restore(&snapshot).unwrap();
        game.move_object(target, Zone::Hand);
        game.move_object(target, Zone::Battlefield);
        kill(&mut game, player, target);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);

        game.restore(&snapshot).unwrap();
        game.remove_abilities_exact(
            &[game.object_ref(grant)],
            game.object_ref(grant),
            player,
            AnimationDuration::Permanent,
        );
        kill(&mut game, player, target);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);

        game.restore(&snapshot).unwrap();
        game.finish_cleanup();
        assert!(game.observe(player).permanent_damage_history.is_empty());
    }
}

#[test]
fn same_source_damage_keeps_both_controllers_and_prevented_damage_records_neither() {
    let _fixture = fixture_rules::activate(&[
        (Card::GrizzlyBears, &REPLACEMENT),
        (Card::LlanowarElves, &PINGER),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let target = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let shielded = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.add_counter(shielded, CounterKind::Shield, 1);
    ping(&mut game, source, shielded);
    ping(&mut game, source, target);
    game.change_controller(game.object_ref(source), player.other());
    ping(&mut game, source, target);
    let damage = game.observe(player).permanent_damage_history;
    assert_eq!(damage.len(), 1);
    assert_eq!((damage[0].amount, damage[0].source_controllers), (2, 3));
    let grant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    kill(&mut game, player, shielded);
    assert_eq!(game.object_view(shielded).zone, Zone::Graveyard);
    kill(&mut game, player, target);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
}

#[path = "../support/vraska_self_death.rs"]
mod vraska_self_death;

#[test]
fn wildwood_escort_exiles_itself_as_vraskas_noncreature_treasure() {
    vraska_self_death::check("Wildwood Escort", "Witness Protection");
}
