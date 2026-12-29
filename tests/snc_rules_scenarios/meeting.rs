//! Face-specific exile legality and independently restricted spell mana.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const THREE: ColorCount = ColorCount::Exactly(3);
const RESTRICTED: Mana = [2, 2, 2, 2, 2, 0];
const PROVIDER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(10),
                result: LibraryExile::Remember,
            },
            Instruction::GrantExiled(ExileGrant {
                access: ExileAccess::CastMatching(ExileCastColor::SpellColorCount(THREE)),
                ..ExileGrant::cast(ExileWindow::ThisTurn)
            }),
            Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::Fixed(RESTRICTED),
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellColorCount(THREE),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            }),
        ],
    ),
    ..CardRules::EMPTY
};

const SIMPLE_REVELATION: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::gain_life(1)]),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

#[test]
fn exact_exile_pool_uses_selected_face_colors_and_retains_ordinary_timing() {
    let _rules = fixture_rules::activate(&[(card("Divination"), &PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        let matching = put(&mut game, player, "Kellan, the Kid", Zone::Library);
        let two_colors = put(&mut game, player, "Lightning Helix", Zone::Library);
        let four_colors = put(&mut game, player, "Atraxa, Grand Unifier", Zone::Library);
        let combined_three = put(&mut game, player, "Cease // Desist", Zone::Library);
        let modal_three = put(&mut game, player, "Gwen Stacy", Zone::Library);
        let adventure_three = put(
            &mut game,
            player,
            "Beluna Grandsquall // Seek Thrills",
            Zone::Library,
        );
        let land = put(&mut game, player, "Forest", Zone::Library);
        let outsider = put(&mut game, player, "Kellan, the Kid", Zone::Exile);
        cast(&mut game, spell, None);
        settle(&mut game);
        for exiled in [
            matching,
            two_colors,
            four_colors,
            combined_three,
            modal_three,
            adventure_three,
            land,
        ] {
            assert_eq!(game.object_view(exiled).zone, Zone::Exile);
        }
        // Ordinary mana does not authorize another color or a second face.
        for invalid in [two_colors, four_colors, modal_three, outsider] {
            reject(&mut game, Action::AnnounceExile { card: invalid });
        }
        for half in [SplitHalf::Left, SplitHalf::Right] {
            reject(
                &mut game,
                Action::AnnounceSplit {
                    card: combined_three,
                    half,
                    method: CastMethod::Normal,
                    flash_surcharge: false,
                },
            );
        }
        reject(&mut game, Action::PlayLand { card: land });
        let legal = Action::AnnounceExile { card: matching };
        let actions = game.legal_actions();
        assert!(actions.contains(&legal));
        assert!(actions.contains(&Action::AnnounceBack { card: modal_three }));
        assert!(actions.contains(&Action::AnnounceAdventure {
            card: adventure_three
        }));
        for _ in 0..2 {
            act(&mut game, Action::Pass);
        }
        assert!(game.observe(player).mana_lots.is_empty());
        reject(&mut game, legal.clone());
        let mut next_main = game.clone();
        next_main.state.step = Step::Main2;
        next_main.state.players[player.index()].mana = [1, 1, 0, 0, 1, 0];
        assert!(next_main.legal_actions().contains(&legal));
        let mut next_turn = next_main.clone();
        next_turn.state.turn += 1;
        reject(&mut next_turn, legal);
    }
}

#[test]
fn tagged_mana_pays_a_three_color_spell_in_hand_and_not_other_payments() {
    let _rules = fixture_rules::activate(&[
        (card("Divination"), &PROVIDER),
        (card("Jeskai Revelation"), &SIMPLE_REVELATION),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let eligible = put(&mut game, player, "Jeskai Revelation", Zone::Hand);
    let two_colors = put(&mut game, player, "Lightning Helix", Zone::Hand);
    let four_colors = put(&mut game, player, "Atraxa, Grand Unifier", Zone::Hand);
    let opponent = player.other();
    let equip = put(&mut game, player, "Short Bow", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 2];
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, RESTRICTED);
    let observation = game.observe(opponent);
    assert_eq!(observation.mana_lots.len(), 1);
    assert_eq!(
        observation.mana_lots[0].restriction,
        ManaRestrictionView::SpellColorCount(THREE)
    );
    assert_eq!(observation.mana_lots[0].amounts, RESTRICTED);
    for invalid in [two_colors, four_colors] {
        reject(&mut game, Action::AnnounceCast { card: invalid });
    }
    assert!(!game.legal_actions().iter().any(|a| matches!(
        a,
        Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } if *card == equip
    )));
    let action = Action::AnnounceCast { card: eligible };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action);
    let partial = game.snapshot();
    let payment = Action::PayCosts {
        payment: [1, 1, 2, 1, 2, 0],
    };
    act(&mut game, payment.clone());
    act(&mut indexed, payment);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[player.index()].mana, [1, 1, 0, 1, 0, 0]);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    indexed.restore(&partial).unwrap();
    act(
        &mut indexed,
        Action::PayCosts {
            payment: [2, 2, 0, 1, 2, 0],
        },
    );
    settle(&mut indexed);
    assert_eq!(
        indexed.state.players[player.index()].mana,
        [0, 0, 2, 1, 0, 0]
    );
}
