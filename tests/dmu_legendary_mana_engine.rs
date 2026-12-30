//! Shared legendary-spell mana restrictions and live legendary-permanent colors.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const WHITE: Mana = [1, 0, 0, 0, 0, 0];
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const NO_MANA: Mana = [0; 6];

const TAP: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const SOURCE: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality {
                    restriction: ManaRestriction::LegendarySpell,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..TAP
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(
                ManaProduction::TapLegendaryPermanentColor,
            )],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};

const ANIMATED_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        program: &[Instruction::ChangeForm {
            subject: Subject::Source,
            mode: AnimationTypeMode::AddCreature,
            spec: &AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Golem"]),
                base: Some((2, 2)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            colors: Some(1),
            base_size: None,
        }],
        ..TAP
    }],
    ..CardRules::EMPTY
};

fn tap(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: NO_MANA,
        counter_payment: Counters::default(),
        production,
    }
}

#[test]
fn restricted_mana_funds_the_legendary_face_and_not_its_adventure() {
    let land = Card::from_name("Evolving Wilds").unwrap();
    let _rules = fixture_rules::activate(&[(land, &SOURCE)]);
    let player = Player::P0;
    let mut root = scenario(player);
    let source = spawn(&mut root, player, land, Zone::Battlefield);
    let beluna = put(
        &mut root,
        player,
        "Beluna Grandsquall // Seek Thrills",
        Zone::Hand,
    );
    root.state.players[player.index()].mana = [0, 0, 0, 1, 1, 2];

    reject(&mut root, Action::AnnounceAdventure { card: beluna });
    let mut floated = root.clone();
    act(&mut floated, tap(source, 0, BLUE));
    assert_eq!(
        floated.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::LegendarySpell
    );
    reject(&mut floated, Action::AnnounceAdventure { card: beluna });
    let printed = floated.object_view(beluna).card;
    let mut nonlegendary = floated.clone();
    nonlegendary.set_copy_recipe(
        nonlegendary.object_ref(beluna),
        CopyRecipe::new(printed).with_exceptions(CopyExceptions {
            remove_legendary: true,
            ..CopyExceptions::NONE
        }),
    );
    reject(&mut nonlegendary, Action::AnnounceCast { card: beluna });

    for (mut game, mana_floated) in [(root, false), (floated, true)] {
        act(&mut game, Action::AnnounceCast { card: beluna });
        if !mana_floated {
            act(&mut game, tap(source, 0, BLUE));
        }
        pay(&mut game);
        assert_eq!(
            game.state.stack.last().unwrap().cast.unwrap().payment,
            [0, 1, 0, 1, 1, 0],
        );
        settle(&mut game);
        assert!(game.on_battlefield(beluna));
    }
}

#[test]
fn the_same_restriction_applies_to_alternative_casts_and_excludes_activations() {
    let land = Card::from_name("Evolving Wilds").unwrap();
    let _rules = fixture_rules::activate(&[(land, &SOURCE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, land, Zone::Battlefield);
    let spell = put(&mut game, player, "Symbiote Spider-Man", Zone::Hand);
    let graveyard_source = put(&mut game, player, "Symbiote Spider-Man", Zone::Graveyard);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, tap(source, 0, BLUE));
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: graveyard_source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, Action::AnnounceCast { card: spell });
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 1, 0, 0, 0, 2],
    );
    settle(&mut game);
    assert!(game.on_battlefield(spell));
    assert_eq!(game.object_view(graveyard_source).zone, Zone::Graveyard);
}

#[test]
fn colors_follow_live_legendary_permanents_and_projected_departures() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    let land = Card::from_name("Evolving Wilds").unwrap();
    let mox = Card::from_name("Mox Jasper").unwrap();
    let _rules = fixture_rules::activate(&[(land, &SOURCE), (mox, &ANIMATED_ARTIFACT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, land, Zone::Battlefield);
    let artifact = spawn(&mut game, player, mox, Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = NO_MANA;
    reject(&mut game, tap(source, 1, GREEN));
    reject(&mut game, tap(source, 1, BLACK));
    reject(&mut game, tap(source, 1, COLORLESS));
    let mut empty = game.clone();
    act(&mut empty, tap(source, 1, NO_MANA));
    assert!(empty.state.objects[source as usize].tapped);
    assert_eq!(empty.state.players[player.index()].mana, NO_MANA);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: artifact,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(artifact).is_creature());
    let red_green = put(
        &mut game,
        player,
        "Hajar, Loyal Bodyguard",
        Zone::Battlefield,
    );
    let blue = put(
        &mut game,
        player,
        "Teferi, Temporal Pilgrim",
        Zone::Battlefield,
    );
    let goal = FundingGoal {
        actor: player,
        source: None,
        reserve: None,
        required: GREEN,
        generic: 0,
    };
    let mut projected = FundingState::from_game(&game, &goal);
    projected
        .resources
        .iter_mut()
        .find(|resource| resource.id == red_green)
        .unwrap()
        .object
        .zone = Zone::Exile;
    assert_eq!(
        ManaProduction::TapLegendaryPermanentColor.in_world(&projected, source),
        ManaProduction::Choice { mask: 3, amount: 1 },
    );
    assert_eq!(game.object_view(red_green).zone, Zone::Battlefield);

    let root = game.snapshot();
    let action = tap(source, 1, WHITE);
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[player.index()].mana, WHITE);
    indexed.restore(&root).unwrap();
    indexed.move_object(blue, Zone::Graveyard);
    reject(&mut indexed, tap(source, 1, BLUE));
    act(&mut indexed, tap(source, 1, RED));
    assert_eq!(indexed.state.players[player.index()].mana, RED);
}
