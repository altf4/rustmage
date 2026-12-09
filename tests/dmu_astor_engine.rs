//! Live subtype grants share the ordinary equip and crew payment paths.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const EQUIP_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};

const GRANTOR: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            sorcery: true,
            targets: EQUIP_TARGET,
            program: &[Instruction::AttachSource],
            ..ACTIVATION
        },
        ActivatedAbility {
            program: &[Instruction::Crew { minimum: 1 }],
            ..ACTIVATION
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
                subtype: "Equipment",
                ability: 0,
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeActivation {
                subtype: "Vehicle",
                ability: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};

fn grant(game: &Game, source: CardId, grantor: CardId, ability: u16) -> Action {
    Action::AnnounceSubtypeGrant {
        source: game.object_ref(source),
        grantor: game.object_ref(grantor),
        ability,
    }
}

fn printed(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn printed_and_two_granted_equip_abilities_keep_separate_costs_and_sources() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANTOR)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let equipment = put(&mut game, player, "Red Mage's Rapier", Zone::Battlefield);
        let enemy_equipment = put(
            &mut game,
            player.other(),
            "Red Mage's Rapier",
            Zone::Battlefield,
        );
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let gain = grant(&game, equipment, first, 0);
        let other_gain = grant(&game, equipment, second, 0);

        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut game, printed(equipment));
        assert!(game.legal_actions().contains(&gain));
        assert!(game.legal_actions().contains(&other_gain));
        let opposing = grant(&game, enemy_equipment, first, 0);
        reject(&mut game, opposing);
        let wrong_subtype = grant(&game, own, first, 0);
        reject(&mut game, wrong_subtype);

        let mut enough = game.clone();
        enough.state.players[player.index()].mana[5] = 3;
        assert!(enough.legal_actions().contains(&printed(equipment)));
        assert!(enough.legal_actions().contains(&gain));
        assert!(enough.legal_actions().contains(&other_gain));

        let mut combat = game.clone();
        combat.state.step = Step::BeginCombat;
        reject(&mut combat, gain.clone());
        let snapshot = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == gain)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        act(&mut game, gain);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&snapshot).unwrap();

        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        let activation = game.state.stack.last().unwrap();
        assert_eq!(
            activation.source.unwrap().object,
            game.object_ref(equipment)
        );
        assert_eq!(
            activation.attachment_trigger.as_ref().unwrap().grantor,
            game.object_ref(first)
        );

        game.move_object(first, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(
            game.object_view(equipment).attached_to,
            Some(game.object_ref(own))
        );
    }
}

#[test]
fn granted_crew_is_instant_speed_and_has_its_own_contributor_cost() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANTOR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let vehicle = put(&mut game, player, "Detention Chariot", Zone::Battlefield);
    let pilot = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[first as usize].tapped = true;
    game.state.objects[second as usize].tapped = true;
    game.state.players[player.index()].mana = [0; 6];
    game.state.step = Step::BeginCombat;
    game.state.active = player.other();

    let crew = grant(&game, vehicle, first, 1);
    let concurrent = grant(&game, vehicle, second, 1);
    reject(&mut game, printed(vehicle));
    assert!(game.legal_actions().contains(&concurrent));

    let mut enough = game.clone();
    enough.state.objects[first as usize].tapped = false;
    assert!(enough.legal_actions().contains(&printed(vehicle)));
    assert!(enough.legal_actions().contains(&crew));

    act(&mut game, crew);
    let selection = game.observe(player).crew_choice.unwrap();
    assert_eq!(selection.minimum, 1);
    assert_eq!(selection.source, game.object_ref(vehicle));
    reject(&mut game, Action::FinishCrew);
    let enemy = game.object_ref(opponent);
    reject(&mut game, Action::ChooseCrewer { object: enemy });
    let object = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    assert!(game.object_view(pilot).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    let activation = game.state.stack.last().unwrap();
    assert_eq!(activation.crew.as_ref().unwrap().contributors, [object]);
    assert_eq!(activation.source.unwrap().object, game.object_ref(vehicle));
    settle(&mut game);
    assert!(game.is_creature(vehicle));
    assert_eq!(stats(&game, vehicle), (6, 6));
    reject(&mut game, concurrent);
}

#[test]
fn the_grant_follows_current_copied_subtypes_control_and_provider_abilities() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRANTOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let pilot = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    let plain = grant(&game, recipient, provider, 0);
    reject(&mut game, plain.clone());

    let source = game.object_ref(provider);
    game.apply_temporary_copy(
        source,
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    game.state.objects[provider as usize].tapped = true;
    reject(&mut game, plain.clone());

    let equipment = Card::from_name("Red Mage's Rapier").unwrap();
    let vehicle = Card::from_name("Detention Chariot").unwrap();
    let subject = game.object_ref(recipient);
    game.apply_temporary_copy(subject, CopyRecipe::new(equipment), CopyDeadline::EndOfTurn);
    assert!(game.has_subtype(recipient, "Equipment"));
    assert!(game.legal_actions().contains(&plain));
    let crew = grant(&game, recipient, provider, 1);
    reject(&mut game, crew.clone());

    game.apply_temporary_copy(subject, CopyRecipe::new(vehicle), CopyDeadline::EndOfTurn);
    assert!(!game.has_subtype(recipient, "Equipment"));
    assert!(game.has_subtype(recipient, "Vehicle"));
    reject(&mut game, plain);
    assert!(game.legal_actions().contains(&crew));

    let mut stolen = game.clone();
    stolen.record_control(subject, player.other(), None);
    reject(&mut stolen, crew.clone());

    let mut provider_changed = game.clone();
    provider_changed.apply_temporary_copy(
        source,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::EndOfTurn,
    );
    reject(&mut provider_changed, crew.clone());

    act(&mut game, crew);
    let pilot = game.object_ref(pilot);
    act(&mut game, Action::ChooseCrewer { object: pilot });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);
    assert!(game.is_creature(recipient));
    assert_eq!(stats(&game, recipient), (6, 6));
}
