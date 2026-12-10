//! Intrinsic as-though flash applies only to affordable declarations of X.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
use support::*;

const DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        self_cast_timing: Some(SelfCastTiming::AsThoughFlashAtMostX(3)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const DRAW_WITH_FLASH: CardRules = CardRules {
    keywords: Keywords::FLASH,
    ..DRAW
};

const RESTRICTED_BLUE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 6, 0, 0, 0, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::SpellManaValueAtLeast(6),
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn scrutiny() -> Card {
    Card::from_name("Finale of Revelation").unwrap()
}

fn off_turn(player: Player) -> Game {
    let mut game = scenario(player.other());
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    game
}

fn maximum(game: &Game) -> u32 {
    game.x_choice().unwrap().intervals.last().unwrap().maximum
}

#[test]
fn main_phase_with_an_empty_stack_allows_larger_x() {
    let _rules = fixture_rules::activate(&[(scrutiny(), &DRAW)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, scrutiny(), Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    assert!(maximum(&game) >= 4);
    act(&mut game, Action::ChooseX { value: 4 });
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().x, Some(4));
    settle(&mut game);
    assert_eq!(game.hand_count(player), 4);
}

#[test]
fn off_turn_caps_x_from_each_allowed_origin_and_rolls_back_rejected_choices() {
    let _rules = fixture_rules::activate(&[(scrutiny(), &DRAW)]);
    for player in [Player::P0, Player::P1] {
        for origin in [Zone::Hand, Zone::Exile, Zone::Graveyard, Zone::Library] {
            let mut game = off_turn(player);
            let spell = spawn(&mut game, player, scrutiny(), origin);
            let object = game.object_ref(spell);
            let announce = match origin {
                Zone::Hand => Action::AnnounceCast { card: spell },
                Zone::Exile => {
                    reject(&mut game, Action::AnnounceExile { card: spell });
                    game.grant_exile_play_permission(player, object, false);
                    Action::AnnounceExile { card: spell }
                }
                Zone::Graveyard => {
                    reject(&mut game, Action::AnnounceCast { card: spell });
                    game.grant_graveyard_permission(player, object, GraveyardCastKind::Cast);
                    Action::AnnounceCast { card: spell }
                }
                Zone::Library => {
                    reject(&mut game, Action::AnnounceCast { card: spell });
                    game.state.players[player.index()].library_top_play = true;
                    Action::AnnounceCast { card: spell }
                }
                _ => unreachable!(),
            };
            act(&mut game, announce);
            assert_eq!(
                game.x_choice().unwrap().intervals,
                [XInterval {
                    minimum: 0,
                    maximum: 3,
                }]
            );
            assert!(game.observe(player.other()).x_choice.is_none());
            assert!(
                !game
                    .state
                    .stack
                    .iter()
                    .any(|item| item.source.is_some_and(|s| s.id == spell))
            );

            let choice = game.snapshot();
            let revision = game.revision();
            let actions = game.legal_actions();
            reject(&mut game, Action::ChooseX { value: 4 });
            assert_eq!(
                game.apply_index(player, revision, actions.len()),
                Err(Error::IllegalAction)
            );
            assert_eq!(game.snapshot(), choice);
            assert_eq!(game.revision(), revision);

            let three = Action::ChooseX { value: 3 };
            let index = actions.iter().position(|action| *action == three).unwrap();
            let mut indexed = game.clone();
            indexed.apply_index(player, revision, index).unwrap();
            act(&mut game, three);
            assert_eq!(game.snapshot(), indexed.snapshot());
            pay(&mut game);
            let packet = game.state.stack.last().unwrap();
            assert_eq!(packet.x, Some(3));
            assert_eq!(packet.cast.unwrap().origin, origin);
            settle(&mut game);
            assert_eq!(game.hand_count(player), 3);

            indexed.restore(&choice).unwrap();
            assert_eq!(maximum(&indexed), 3);
            act(&mut indexed, Action::ChooseX { value: 0 });
            pay(&mut indexed);
            assert_eq!(indexed.state.stack.last().unwrap().x, Some(0));
            settle(&mut indexed);
            assert_eq!(indexed.hand_count(player), 0);
        }
    }
}

#[test]
fn own_turn_response_and_independent_timing_use_their_own_x_domains() {
    let instant = Card::from_name("Opt").unwrap();
    let flash = Card::from_name("High Fae Trickster").unwrap();
    let _rules = fixture_rules::activate(&[
        (scrutiny(), &DRAW),
        (instant, &DRAW),
        (flash, &DRAW_WITH_FLASH),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, scrutiny(), Zone::Hand);
    let waiting = spawn(&mut game, player, instant, Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: waiting });
    act(&mut game, Action::ChooseX { value: 0 });
    pay(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    let mut external = game.clone();
    act(&mut game, Action::AnnounceCast { card: spell });
    assert_eq!(maximum(&game), 3);

    external.grant_sorcery_flash_this_turn(player);
    act(&mut external, Action::AnnounceCast { card: spell });
    assert!(maximum(&external) >= 4);
    act(&mut external, Action::ChooseX { value: 4 });
    pay(&mut external);
    assert_eq!(external.state.stack.last().unwrap().x, Some(4));

    for naturally_instant_speed in [instant, flash] {
        let mut natural = off_turn(player);
        let card = spawn(&mut natural, player, naturally_instant_speed, Zone::Hand);
        act(&mut natural, Action::AnnounceCast { card });
        assert!(maximum(&natural) >= 4);
        act(&mut natural, Action::ChooseX { value: 4 });
        pay(&mut natural);
        assert_eq!(natural.state.stack.last().unwrap().x, Some(4));
    }
}

#[test]
fn off_turn_free_cast_uses_zero_without_an_x_choice() {
    let _rules = fixture_rules::activate(&[(scrutiny(), &DRAW)]);
    let player = Player::P0;
    let mut game = off_turn(player);
    let spell = spawn(&mut game, player, scrutiny(), Zone::Exile);
    game.grant_exile_free_permission(player, game.object_ref(spell));
    game.state.players[player.index()].mana = [0; 6];
    act(
        &mut game,
        Action::AnnounceExileFree {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    assert!(game.x_choice().is_none());
    reject(&mut game, Action::ChooseX { value: 1 });
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.cast.unwrap().method, CastMethod::Free);
    assert_eq!(packet.x, Some(0));
    settle(&mut game);
    assert_eq!(game.hand_count(player), 0);
}

#[test]
fn timing_does_not_advertise_a_cast_when_only_larger_x_is_fundable() {
    let mana_source = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(scrutiny(), &DRAW), (mana_source, &RESTRICTED_BLUE)]);
    let player = Player::P0;
    for sorcery in [false, true] {
        let mut game = if sorcery {
            scenario(player)
        } else {
            off_turn(player)
        };
        spawn(&mut game, player, mana_source, Zone::Battlefield);
        game.state.players[player.index()].mana = [0; 6];
        let card = spawn(&mut game, player, scrutiny(), Zone::Hand);
        let announce = Action::AnnounceCast { card };
        if sorcery {
            act(&mut game, announce);
            assert_eq!(
                game.x_choice().unwrap().intervals,
                [XInterval {
                    minimum: 4,
                    maximum: 4,
                }]
            );
        } else {
            assert!(!game.legal_actions().contains(&announce));
            reject(&mut game, announce);
        }
    }
}
