//! An attached creature's current controller supplies a combat requirement.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ATTACHED_PLAYER: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::RequireAttacksAgainstAttachedController],
    }],
    ..CardRules::EMPTY
};

const OPPOSING_PLAYER_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerTax {
            amount: 2,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

const DESTROY_PERMANENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn begin_attack_choice(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn add_defenders(game: &mut Game, player: Player) -> (CardId, ObjectRef) {
    let defender = put(game, player.other(), "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        game,
        player.other(),
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    (defender, game.object_ref(walker))
}

fn attach_requirement(game: &mut Game, player: Player, defender: CardId) -> CardId {
    let aura = put(game, player, "Charmed Sleep", Zone::Hand);
    cast(game, aura, Some(Target::Card(defender)));
    settle(game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(defender))
    );
    aura
}

#[test]
fn the_requirement_tracks_the_enchanted_creature_controller_and_applies_to_every_attacker() {
    let _fixture = fixture_rules::activate(&[
        (card("Charmed Sleep"), &ATTACHED_PLAYER),
        (card("Opt"), &DESTROY_PERMANENT),
    ]);
    let player = Player::P1;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let (defender, walker) = add_defenders(&mut game, player);
    let aura = attach_requirement(&mut game, player, defender);

    let mut new_controller = game.clone();
    new_controller.record_control(new_controller.object_ref(defender), player, None);
    begin_attack_choice(&mut new_controller);
    assert!(
        new_controller
            .legal_actions()
            .contains(&Action::FinishAttackers)
    );
    assert!(
        new_controller
            .legal_actions()
            .contains(&Action::AttackPlaneswalker {
                card: attacker,
                defender: walker,
            })
    );

    let mut no_aura = game.clone();
    let spell = put(&mut no_aura, player, "Opt", Zone::Hand);
    cast(&mut no_aura, spell, Some(Target::Card(aura)));
    settle(&mut no_aura);
    assert_eq!(no_aura.object_view(aura).zone, Zone::Graveyard);
    begin_attack_choice(&mut no_aura);
    assert!(no_aura.legal_actions().contains(&Action::FinishAttackers));

    begin_attack_choice(&mut game);
    reject(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::AttackPlaneswalker {
            card: attacker,
            defender: walker,
        },
    );
    act(&mut game, Action::Attack { card: attacker });
    reject(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Attack { card: second });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.attackers.len(), 2);
    assert!(
        game.state
            .attackers
            .iter()
            .all(|attack| { attack.defender == Some(CombatDefender::Player(player.other())) })
    );
}

#[test]
fn an_attached_controller_requirement_applies_past_the_matching_limit() {
    let _fixture = fixture_rules::activate(&[(card("Charmed Sleep"), &ATTACHED_PLAYER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let (defender, walker) = add_defenders(&mut game, player);
    attach_requirement(&mut game, player, defender);
    for _ in 0..64 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    begin_attack_choice(&mut game);
    let mut gone = game.clone();
    gone.record_control(gone.object_ref(defender), player, None);
    act(&mut gone, Action::FinishAttackers);

    reject(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::AttackPlaneswalker {
            card: attacker,
            defender: walker,
        },
    );
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
}

#[test]
fn a_taxed_player_attack_remains_optional_and_does_not_force_a_walker_attack() {
    let _fixture = fixture_rules::activate(&[
        (card("Charmed Sleep"), &ATTACHED_PLAYER),
        (card("Candy Trail"), &OPPOSING_PLAYER_TAX),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let (defender, walker) = add_defenders(&mut game, player);
    put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    attach_requirement(&mut game, player, defender);
    begin_attack_choice(&mut game);

    let mut empty = game.clone();
    act(&mut empty, Action::FinishAttackers);
    assert!(empty.state.attackers.is_empty());

    let mut no_mana = game.clone();
    no_mana.state.players[player.index()].mana = [0; 6];
    reject(&mut no_mana, Action::Attack { card: attacker });
    act(
        &mut no_mana,
        Action::AttackPlaneswalker {
            card: attacker,
            defender: walker,
        },
    );
    act(&mut no_mana, Action::FinishAttackers);
    assert_eq!(
        no_mana.state.attackers[0].defender,
        Some(CombatDefender::Planeswalker(walker))
    );

    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    assert!(matches!(game.state.pending, Pending::AttackPayment { .. }));
}
