use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const COLORS: u8 = (1 << 1) | (1 << 2) | (1 << 3);
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GREEN: Mana = [0, 0, 0, 0, 1, 0];
const FIXER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::GrantLandManaChoiceUntilSourceCast { colors: COLORS }],
    }],
    ..CardRules::EMPTY
};

fn activate_fixer(game: &mut Game, player: Player, land: CardId) -> ObjectRef {
    let source = put(game, player, "Goblin Piker", Zone::Hand);
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    pay(game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    settle(game);
    game.object_ref(source)
}

fn granted_action(land: CardId, grantor: ObjectRef, production: Mana) -> Action {
    Action::TapGrantedMana {
        card: land,
        grantor,
        production,
    }
}

#[test]
fn linked_land_grant_funds_its_source_cast_then_expires() {
    let definition = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &FIXER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 3, 0];
    let exile = activate_fixer(&mut game, player, land);
    assert_eq!(game.state.players[player.index()].mana, GREEN);

    let announce = Action::AnnounceExile { card: exile.card };
    let tap_red = granted_action(land, exile, RED);
    for production in [RED, [0, 1, 0, 0, 0, 0], [0, 0, 1, 0, 0, 0]] {
        assert!(
            game.legal_actions()
                .contains(&granted_action(land, exile, production))
        );
    }
    reject(&mut game, granted_action(land, exile, GREEN));
    let mut without_red = game.clone();
    without_red.state.objects[land as usize].tapped = true;
    reject(&mut without_red, announce.clone());

    act(&mut game, announce);
    let snapshot = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &tap_red)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, tap_red.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&snapshot).unwrap();
    act(&mut indexed, tap_red.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());

    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(exile.card).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    game.state.objects[land as usize].tapped = false;
    reject(&mut game, tap_red);
    assert!(
        game.legal_actions()
            .contains(&Action::TapMana { card: land })
    );
}

#[test]
fn linked_land_grant_survives_uncast_departure_but_not_recipient_blink() {
    let definition = Card::from_name("Goblin Piker").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &FIXER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let exile = activate_fixer(&mut game, player, land);
    let tap_red = granted_action(land, exile, RED);
    game.move_object(exile.card, Zone::Graveyard);
    assert!(game.legal_actions().contains(&tap_red));
    game.move_object(land, Zone::Exile);
    game.move_object(land, Zone::Battlefield);
    reject(&mut game, tap_red);
    assert!(
        game.legal_actions()
            .contains(&Action::TapMana { card: land })
    );
}
