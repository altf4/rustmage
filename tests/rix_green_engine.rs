//! Shared Rivals green and transforming-card engine rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ACTIVATE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
const LINKED_HAND: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: Some(false),
    artifact_enchantment_or_token: false,
    subtype: None,
};
const GATEWAY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandLinked,
                players: PlayerSet::Controller,
                filter: LINKED_HAND,
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfLinkedExileDistinctManaValues {
                minimum: 5,
                skip: 3,
            },
            Instruction::GainLife(PlayerSet::Controller, 5),
            Instruction::UntapSource,
            Instruction::TransformSource,
        ],
        ..ACTIVATE
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate_target(game: &mut Game, source: CardId, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    pay(game);
}

fn choose_gateway_exile(game: &mut Game, gateway: CardId, choice: CardId) {
    activate_target(game, gateway, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(game.observe(Player::P0).effect_choice.is_some());
    assert!(game.observe(Player::P1).effect_choice.is_none());
    let object = game.object_ref(choice);
    act(game, Action::SelectResolutionExile { object });
    settle(game);
    assert_eq!(game.object_view(choice).zone, Zone::Exile);
}

#[test]
fn five_distinct_current_linked_mana_values_transform_after_a_private_hand_choice() {
    let front = card("Treasure Map");
    let back = card("Treasure Cove");
    let _rules = fixture_rules::activate(&[(front, &GATEWAY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let gateway = spawn(&mut game, player, front, Zone::Battlefield);
    let original = game.object_ref(gateway);
    let inputs: Vec<_> = [
        "Forest",
        "Opt",
        "Grizzly Bears",
        "Bear Cub",
        "Garruk's Uprising",
    ]
    .into_iter()
    .map(|name| put(&mut game, player, name, Zone::Hand))
    .collect();
    let keys: Vec<_> = (0..inputs.len())
        .map(|_| put(&mut game, player, "Manifold Key", Zone::Battlefield))
        .collect();
    for (&choice, &key) in inputs.iter().zip(&keys) {
        choose_gateway_exile(&mut game, gateway, choice);
        assert_eq!(game.object_view(gateway).card, front);
        assert!(game.object_view(gateway).tapped);
        assert_eq!(life(&game, player), 20);
        activate_target(&mut game, key, Some(gateway));
        settle(&mut game);
        assert!(!game.object_view(gateway).tapped);
    }

    let fifth_value = put(&mut game, player, "Hill Giant", Zone::Library);
    let mut lost_link = game.clone();
    lost_link.move_object(inputs[0], Zone::Graveyard);
    choose_gateway_exile(&mut lost_link, gateway, fifth_value);
    assert_eq!(lost_link.object_view(gateway).card, front);
    assert!(lost_link.object_view(gateway).tapped);
    assert_eq!(life(&lost_link, player), 20);

    choose_gateway_exile(&mut game, gateway, fifth_value);
    assert_eq!(game.object_ref(gateway), original);
    assert_eq!(game.object_view(gateway).card, back);
    assert!(!game.object_view(gateway).tapped);
    assert_eq!(life(&game, player), 25);
}
