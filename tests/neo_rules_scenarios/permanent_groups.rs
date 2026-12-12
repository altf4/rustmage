use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BOTH_PRESENT: StatValue = StatValue::ControlsEachPermanentType(16 | 32);
const MODES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Gain 1 life",
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        },
        SpellMode {
            text: "Gain 2 life",
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
    ]),
    extras: &CardExtras {
        cast_mode_requirements: &[(1, BOTH_PRESENT)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const fn spell(program: &'static [Instruction]) -> CardRules {
    CardRules {
        effect: Effect::Spell(TargetPlan::NONE, program),
        ..CardRules::EMPTY
    }
}
const DEATH_EXILE: CardRules = spell(&[Instruction::ExileAllCreatureDeathsThisTurn]);
const RAT_CONTROL: CardRules = spell(&[Instruction::GainControlOfTokensWithSubtype("Rat")]);
const UNTAP: CardRules = spell(&[Instruction::UntapControlledLandsUpTo(3)]);

#[test]
fn mode_accepts_separate_or_dual_type_permanents_and_remains_chosen_after_removal() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &MODES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let cast_card = put(&mut game, player, "Divination", Zone::Hand);
        let artifact = put(&mut game, player, "Hoard Hauler", Zone::Battlefield);
        let enchantment = put(
            &mut game,
            player.other(),
            "Nowhere to Run",
            Zone::Battlefield,
        );
        let mode = Action::ChooseMode { mode: 1 };
        let mut only_artifact = game.clone();
        act(&mut only_artifact, Action::AnnounceCast { card: cast_card });
        reject(&mut only_artifact, mode.clone());

        let mut separate = game.clone();
        separate.change_controller(separate.object_ref(enchantment), player);
        act(&mut separate, Action::AnnounceCast { card: cast_card });
        assert!(separate.legal_actions().contains(&mode));

        game.add_characteristics_to(
            &[game.object_ref(artifact)],
            CharacteristicAddition {
                card_types: 32,
                creature_types: &[],
                colors: 0,
                duration: AnimationDuration::Permanent,
            },
        );
        act(&mut game, Action::AnnounceCast { card: cast_card });
        act(&mut game, mode);
        pay(&mut game);
        game.move_object(artifact, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.observe(player).players[player.index()].life, 22);
    }
}

#[test]
fn turn_wide_creature_replacement_affects_either_controller_and_later_creatures() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &DEATH_EXILE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let card = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, card, None);
    settle(&mut game);
    let second = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    for creature in [first, second] {
        game.move_object(creature, Zone::Graveyard);
        assert_eq!(game.object_view(creature).zone, Zone::Exile);
    }
    game.move_object(land, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(
        game.stat_value(
            StatValue::CreaturesDiedThisTurn,
            game.object_ref(card),
            player
        ),
        0
    );
    game.finish_cleanup();
    game.move_object(first, Zone::Battlefield);
    game.move_object(first, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
}

#[test]
fn control_batch_includes_own_and_opposing_rat_tokens_and_excludes_other_objects() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RAT_CONTROL)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let nontoken = put(&mut game, player.other(), "Burglar Rat", Zone::Battlefield);
    let rat_token = Card(5323); // Lord Skitter's Rat token
    let own = game.create_token_batch_capture(player, rat_token, 1, false, None, true)[0];
    let opposing =
        game.create_token_batch_capture(player.other(), rat_token, 1, false, None, true)[0];
    let bear =
        game.create_token_batch_capture(player.other(), Card::GrizzlyBears, 1, false, None, true)
            [0];
    let card = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, card, None);
    settle(&mut game);
    let later = game.create_token_batch_capture(player.other(), rat_token, 1, false, None, true)[0];
    game.finish_cleanup();
    for object in [own, opposing] {
        assert_eq!(game.object_view(object.card).controller, player);
    }
    for id in [nontoken, bear.card, later.card] {
        assert_eq!(game.object_view(id).controller, player.other());
    }
}

#[test]
fn controlled_land_untap_is_optional_and_rejects_opposing_lands_before_any_mutation() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &UNTAP)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Forest", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    for land in [own, foreign] {
        game.state.objects[land as usize].tapped = true;
    }
    let card = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, card, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let select = |id| Action::SelectLand {
        object: game.object_ref(id),
    };
    let own_land = select(own);
    let opposing_land = select(foreign);
    reject(&mut game, opposing_land);
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLandSelection);
    assert!(declined.object_view(own).tapped);
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &own_land)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, own_land);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut game, Action::FinishLandSelection);
    assert!(!game.object_view(own).tapped);
    assert!(game.object_view(foreign).tapped);
}
