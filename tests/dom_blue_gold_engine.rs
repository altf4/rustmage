//! Shared Dominaria blue and multicolor behavior played through public actions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn play_available(game: &Game, wanted: CardId) -> bool {
    game.legal_actions().iter().any(|action| {
        matches!(action, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == wanted)
    })
}

const HISTORIC_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastTiming(0, CastFilter::Historic),
            StaticAbilityFragment::CannotBeBlockedAfterHistoricCast,
        ],
    }],
    extras: &CardExtras {
        cast_timing_grants: &[CastFilter::Historic],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn historic_cast_uses_one_live_union_across_timing_triggers_and_combat() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HISTORIC_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player.other());
        let provider = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let artifact = put(&mut game, player, "The Irencrag", Zone::Hand);
        let saga = put(&mut game, player, "The Modern Age", Zone::Hand);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Hand);
        let blocked = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        act(&mut game, Action::Pass);

        assert!(play_available(&game, artifact));
        assert!(play_available(&game, saga));
        assert!(!play_available(&game, ordinary));
        let before = game.state.players[player.index()].cards_drawn_this_turn;
        cast(&mut game, artifact, None);
        assert_eq!(game.state.stack.len(), 2);
        pass_pair(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            before + 1
        );
        pass_pair(&mut game);
        assert_eq!(
            game.state.objects[artifact as usize].zone,
            Zone::Battlefield
        );
        assert!(
            game.state.players[player.index()]
                .turn_facts
                .historic_spell_cast
        );
        assert!(
            !game.state.players[player.other().index()]
                .turn_facts
                .historic_spell_cast
        );

        game.move_object(provider, Zone::Graveyard);
        if game.actor() != Some(player) {
            act(&mut game, Action::Pass);
        }
        assert!(!play_available(&game, saga));

        // A new incarnation can use the spell history accumulated before it entered.
        let runner = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        game.state.active = player;
        game.state.step = Step::Blockers;
        assert!(!game.can_block_pair(blocked, runner));
        game.state.players[player.index()].turn_facts = Default::default();
        assert!(game.can_block_pair(blocked, runner));
    }
}

const HISTORIC_LIBRARY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 4,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Historic,
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomRandom,
        })],
    ),
    ..CardRules::EMPTY
};

#[test]
fn historic_library_filter_keeps_eligibility_private_and_accepts_legendary_land() {
    let spell_definition = card("Opt");
    let _rules = fixture_rules::activate(&[(spell_definition, &HISTORIC_LIBRARY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, spell_definition, Zone::Hand);
        let land = put(&mut game, player, "Plaza of Heroes", Zone::Library);
        let artifact = put(&mut game, player, "The Irencrag", Zone::Library);
        let saga = put(&mut game, player, "The Modern Age", Zone::Library);
        let blank = put(&mut game, player, "Hill Giant", Zone::Library);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let view = game.observe(player).library_selection.unwrap();
        assert_eq!(view.candidates.len(), 3);
        for id in [land, artifact, saga] {
            assert!(view.candidates.contains(&game.object_ref(id)));
        }
        assert!(game.observe(player.other()).library_selection.is_none());
        reject(&mut game, Action::SelectLibrary { card: blank });
        act(&mut game, Action::SelectLibrary { card: land });
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        assert_eq!(game.state.objects[land as usize].zone, Zone::Hand);
        assert_eq!(game.state.objects[artifact as usize].zone, Zone::Library);
        assert!(
            !game.state.players[player.index()]
                .turn_facts
                .historic_spell_cast
        );
    }
}

const HISTORIC_HAND_FILTER: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

const HISTORIC_DISCARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[CostMatch::Historic],
                },
                filter: HISTORIC_HAND_FILTER,
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandFiltered {
            filter: SearchFilter::Historic,
            skip: 0,
        }],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn historic_discard_proposal_and_private_hand_entry_share_eligibility() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HISTORIC_DISCARD)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Hand);
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, activate.clone());
        let land = put(&mut game, player, "Plaza of Heroes", Zone::Hand);
        let artifact = put(&mut game, player, "The Irencrag", Zone::Hand);
        act(&mut game, activate);
        let object = game.object_ref(land);
        for _ in 0..12 {
            if game.state.announcing.is_none() {
                break;
            }
            choose(&mut game, |action| match action {
                Action::Discard { card } => *card == land,
                Action::ChooseAdditionalCost { object: offered } => *offered == object,
                Action::BeginOrderedCosts
                | Action::ChooseActivationCost { .. }
                | Action::FinishAdditionalCostGroup
                | Action::PayCosts { .. } => true,
                _ => false,
            });
        }
        assert_eq!(game.state.objects[land as usize].zone, Zone::Graveyard);
        pass_pair(&mut game);
        assert!(game.observe(player.other()).effect_choice.is_none());
        let ordinary = game.object_ref(ordinary);
        reject(&mut game, Action::ChooseEffectObject { object: ordinary });
        let object = game.object_ref(artifact);
        act(&mut game, Action::ChooseEffectObject { object });
        assert_eq!(
            game.state.objects[artifact as usize].zone,
            Zone::Battlefield
        );
        assert!(
            !game.state.players[player.index()]
                .turn_facts
                .historic_spell_cast
        );
    }
}
