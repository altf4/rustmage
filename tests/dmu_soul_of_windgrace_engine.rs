//! Exact optional land recovery and the three independent land-discard activations.
mod support;

use rustmage::Card;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;
use support::*;

const DISCARD_LAND: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::Discard,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 2,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
};
const fn ability(colored: Mana, generic: u32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            colored,
            generic,
            mana_component: true,
            additional: Some(DISCARD_LAND),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }
}
const WINDGRACE: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::MayChooseAnyGraveyardLandReturn { tapped: true }],
    }],
    activated: &[
        ability(
            [0, 0, 0, 0, 1, 0],
            0,
            &[Instruction::GainLife(PlayerSet::Controller, 3)],
        ),
        ability(
            [0, 0, 0, 1, 0, 0],
            1,
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        ability(
            [0, 0, 1, 0, 0, 0],
            2,
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
                Instruction::TapSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn entry_trigger_recovers_exact_tapped_land_for_its_controller_from_either_graveyard() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WINDGRACE)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let foreign_land = put(&mut game, player.other(), "Mountain", Zone::Graveyard);
        let own_land = put(&mut game, player, "Forest", Zone::Graveyard);
        let other = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
        let hand_land = put(&mut game, player, "Island", Zone::Hand);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        let original_source = game.object_ref(source);
        assert_eq!(game.state.stack.len(), 1);
        assert!(game.state.stack[0].targets.is_empty());
        game.change_controller(original_source, player.other());
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(player));
        for viewer in [player, player.other()] {
            let observed = game.observe(viewer).effect_choice.unwrap();
            assert_eq!(
                observed.candidates,
                [game.object_ref(foreign_land), game.object_ref(own_land)]
            );
            assert!(observed.optional);
        }
        reject(&mut game, Action::Pass);
        for id in [other, hand_land] {
            let object = game.object_ref(id);
            reject(&mut game, Action::SelectLand { object });
        }
        let object = game.object_ref(foreign_land);
        let wrong_generation = ObjectRef {
            generation: object.generation + 1,
            ..object
        };
        reject(
            &mut game,
            Action::SelectLand {
                object: wrong_generation,
            },
        );

        let saved = game.snapshot();
        let choice = Action::SelectLand { object };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());
        let recovered = game.object_view(foreign_land);
        assert_eq!(recovered.zone, Zone::Battlefield);
        assert_eq!(recovered.owner, player.other());
        assert_eq!(recovered.controller, player);
        assert!(recovered.tapped);
        assert_ne!(recovered.reference, object);

        indexed.restore(&saved).unwrap();
        act(&mut indexed, Action::FinishLandSelection);
        assert_eq!(indexed.object_view(foreign_land).zone, Zone::Graveyard);
        assert_eq!(indexed.object_view(own_land).zone, Zone::Graveyard);
    }
}

#[test]
fn declaring_the_source_as_an_attacker_allows_the_same_optional_recovery() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WINDGRACE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    let object = game.object_ref(land);
    act(&mut game, Action::SelectLand { object });
    assert!(game.on_battlefield(land));
    assert!(game.object_view(land).tapped);
    assert_eq!(game.object_view(land).controller, player);
}

#[test]
fn all_activations_cost_a_land_and_only_the_black_effect_taps_the_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WINDGRACE)]);
    let player = Player::P0;
    for (slot, mana) in [
        (0, [0, 0, 0, 0, 1, 0]),
        (1, [0, 0, 0, 1, 0, 1]),
        (2, [0, 0, 1, 0, 0, 2]),
    ] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let other = put(&mut game, player, "Bear Cub", Zone::Hand);
        let rival = put(&mut game, player.other(), "Island", Zone::Hand);
        let draw = put(&mut game, player, "Opt", Zone::Library);
        game.state.players[player.index()].mana = mana;
        let announce = Action::AnnounceActivate {
            card: source,
            ability: slot,
            counter_payment: Counters::default(),
        };
        reject(&mut game, announce.clone());
        let land = put(&mut game, player, "Forest", Zone::Hand);
        let mut unfunded = game.clone();
        unfunded.state.players[player.index()].mana = [0; 6];
        reject(&mut unfunded, announce.clone());

        // The black ability can activate while tapped, then tap its source
        // again on resolution if it becomes untapped after paying the costs.
        game.state.objects[source as usize].tapped = slot == 2;
        act(&mut game, announce);
        for unpayable in [other, rival] {
            let object = game.object_ref(unpayable);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let object = game.object_ref(land);
        let cost = Action::ChooseAdditionalCost { object };
        assert!(game.observe(player.other()).additional_cost.is_none());
        act(&mut game, cost);
        pay(&mut game);
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        game.state.objects[source as usize].tapped = false;
        settle(&mut game);

        assert_eq!(
            game.state.players[player.index()].life,
            if slot == 0 { 23 } else { 20 }
        );
        assert_eq!(
            game.object_view(draw).zone,
            if slot == 1 { Zone::Hand } else { Zone::Library }
        );
        assert_eq!(game.object_view(source).tapped, slot == 2);
        assert_eq!(
            game.keywords(source).contains(Keywords::INDESTRUCTIBLE),
            slot == 2
        );
        if slot == 2 {
            game.finish_cleanup();
            assert!(!game.keywords(source).contains(Keywords::INDESTRUCTIBLE));
        }
    }
}
