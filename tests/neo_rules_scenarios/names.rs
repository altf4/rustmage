use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledPermanentsIgnoreLegendRule],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::NontokenCreatureBonusPerSameName],
        },
    ],
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn nontoken_bonus_counts_other_controlled_creatures_with_a_shared_effective_name() {
    let player = Player::P0;
    let provider_card = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider_card, &PROVIDER), (Card::Shock, &COPY)]);
    let mut game = scenario(player);
    spawn(&mut game, player, provider_card, Zone::Battlefield);
    let bear = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let foreign = spawn(
        &mut game,
        player.other(),
        Card::GrizzlyBears,
        Zone::Battlefield,
    );
    let copy_spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, copy_spell, Some(Target::Card(bear)));
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(stats(&game, bear), (3, 3));
    assert_eq!(stats(&game, token), (2, 2));
    assert_eq!(stats(&game, foreign), (2, 2));

    let third = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    game.apply_temporary_copy(
        game.object_ref(third),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    assert_eq!(stats(&game, bear), (4, 4));
    assert_eq!(stats(&game, third), (4, 4));
    game.change_controller(game.object_ref(third), player.other());
    assert_eq!(stats(&game, bear), (3, 3));
    assert_eq!(stats(&game, third), (2, 2));
    let entries: Vec<_> = (0..2)
        .map(|_| {
            let id = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
            game.manifest_entry(game.object_ref(id), player).unwrap()
        })
        .collect();
    game.stage_entries(entries, None);
    assert!(!game.advance_entries());
    let nameless: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|obj| obj.zone == Zone::Battlefield && obj.name.is_empty())
        .collect();
    assert_eq!(nameless.len(), 2);
    for obj in nameless {
        assert_eq!((obj.power, obj.toughness), (2, 2));
    }
}

#[test]
fn losing_the_legend_exemption_reinstates_the_choice_for_the_affected_controller() {
    let player = Player::P1;
    let provider_card = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider_card, &PROVIDER)]);
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, provider_card, Zone::Battlefield);
    let pair = |game: &mut Game, seat| {
        [0, 1].map(|_| put(game, seat, "Alesha, Who Laughs at Fate", Zone::Battlefield))
    };
    let ours = pair(&mut game, player);
    let theirs = pair(&mut game, player.other());
    game.state_based_actions();
    let keep = |game: &Game, id| Action::KeepLegend {
        object: game.object_ref(id),
    };
    let invalid = keep(&game, ours[0]);
    reject(&mut game, invalid);
    let opposing = keep(&game, theirs[0]);
    act(&mut game, opposing);
    assert_eq!(game.object_view(theirs[1]).zone, Zone::Graveyard);
    let removal = put(&mut game, player, "Disenchant", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(provider)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let our_choice = keep(&game, ours[1]);
    act(&mut game, our_choice);
    assert_eq!(game.object_view(ours[0]).zone, Zone::Graveyard);
    assert_eq!(game.object_view(ours[1]).zone, Zone::Battlefield);
}
