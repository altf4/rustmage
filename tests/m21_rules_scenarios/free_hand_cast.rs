use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GRANT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::GrantFreeHandCastThisTurn]),
    ..CardRules::EMPTY
};

const X_INSTANT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const ADDITIONAL_COST: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::SacrificeRange { minimum: 1 },
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn free(card: CardId) -> Action {
    Action::AnnounceFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn free_hand_cast_survives_its_source_and_keeps_x_and_additional_payment_rules() {
    let grant = Card::from_name("Opt").unwrap();
    let instant = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (grant, &GRANT),
        (instant, &X_INSTANT),
        (Card::GrizzlyBears, &ADDITIONAL_COST),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, grant, Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.state.players[player.index()].mana = [0; 6];

    let graveyard_instant = put(&mut game, player, "Think Twice", Zone::Graveyard);
    let hand_land = spawn(&mut game, player, Card::Forest, Zone::Hand);
    let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    reject(&mut game, free(graveyard_instant));
    reject(&mut game, free(hand_land));
    reject(&mut game, free(creature));

    let sacrifice = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    act(&mut game, free(creature));
    let object = game.object_ref(sacrifice);
    act(&mut game, Action::ChooseAdditionalCost { object });
    act(&mut game, Action::FinishAdditionalCostGroup);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);

    let x_spell = spawn(&mut game, player, instant, Zone::Hand);
    let action = free(x_spell);
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|entry| entry == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    reject(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(0));
    assert_eq!(spell.cast.unwrap().payment, [0; 6]);
}

#[test]
fn off_turn_hand_permission_keeps_normal_timing_and_expires_in_cleanup() {
    let grant = Card::from_name("Opt").unwrap();
    let instant = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[(grant, &GRANT), (instant, &X_INSTANT)]);
    let player = Player::P1;
    let mut game = scenario(player.other());
    let source = spawn(&mut game, player, grant, Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, source, None);
    settle(&mut game);
    act(&mut game, Action::Pass);
    game.state.players[player.index()].mana = [0; 6];

    let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    let current_instant = spawn(&mut game, player, instant, Zone::Hand);
    reject(&mut game, free(creature));
    act(&mut game, free(current_instant));
    pay(&mut game);
    settle(&mut game);

    let turn = game.state.turn;
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.turn > turn);
    assert!(
        !game.observe(player).players[player.index()]
            .turn_cast_grants
            .is_some_and(|grants| grants.free_hand_cast)
    );
    let later_instant = spawn(&mut game, player, instant, Zone::Hand);
    assert_eq!(game.actor(), Some(player));
    reject(&mut game, free(later_instant));
}
