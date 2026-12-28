//! Weighted player-attack requirements and live/LKI graveyard-copy targeting.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GRAVEYARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 0,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const CREATURE_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const COPY_TARGET: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Union(&[
        CREATURE_CARD,
        TargetRule::Filtered {
            base: &GRAVEYARD,
            predicate: &TargetPredicate::Subtype("Equipment"),
        },
    ]),
    predicate: &TargetPredicate::ManaValueLessThanSourceCounter(CounterKind::Loyalty),
};
const MUST_ATTACK: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    targets: TargetPlan::Single(TargetSpec {
        rule: TargetRule::Creature,
        min: 0,
        max: 1,
    }),
    program: &[Instruction::RequireTargetsAttackPlayerUntilNextTurn],
};
const COPY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        loyalty: Some(0),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::Single(TargetSpec::one(COPY_TARGET)),
    program: &[Instruction::ExileGraveyardTargetCopyWithNextEndStepExile {
        keywords: Keywords::HASTE,
        ability: 0,
    }],
    ..MUST_ATTACK
};
const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[MUST_ATTACK, COPY],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileDelayedBattlefieldObjects],
    }],
    ..CardRules::EMPTY
};
const ATTACK_TAX: CardRules = CardRules {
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
const TOKEN_DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::DoubleTokens { effects_only: true },
        )],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn source(game: &mut Game, player: Player) -> CardId {
    let id = put(
        game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(id, CounterKind::Loyalty, 4);
    id
}

fn announce(id: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn next_turn(game: &mut Game) {
    game.state.pending = Pending::Priority;
    game.state.priority = game.state.active;
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(game);
    pass_pair(game);
}

fn attackers(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn tokens_named(game: &Game, name: &str) -> Vec<CardId> {
    (0..game.state.objects.len() as CardId)
        .filter(|id| {
            let object = game.object_view(*id);
            object.zone == Zone::Battlefield && object.is_token() && object.name == name
        })
        .collect()
}

#[test]
fn player_attack_requirement_counts_only_player_defenders_and_ends_on_the_resolving_seats_turn() {
    let _rules = fixture_rules::activate(&[
        (named("Ajani, Caller of the Pride"), &WALKER),
        (named("Prophetic Prism"), &ATTACK_TAX),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let walker = source(&mut game, player);
        let defender = put(
            &mut game,
            player,
            "Kaito, Cunning Infiltrator",
            Zone::Battlefield,
        );
        game.add_counter(defender, CounterKind::Loyalty, 5);
        let defender = game.object_ref(defender);
        let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let attack_player = Action::Attack { card: creature };
        let attack_walker = Action::AttackPlaneswalker {
            card: creature,
            defender,
        };

        act(&mut game, announce(walker, 0));
        act(&mut game, target(creature));
        finish_targets(&mut game);
        game.move_object(walker, Zone::Exile);
        settle(&mut game);
        next_turn(&mut game);
        assert_eq!(game.state.active, opponent);
        attackers(&mut game);
        reject(&mut game, Action::FinishAttackers);
        reject(&mut game, attack_walker.clone());

        // The defender need not be the source of the requirement. Extra
        // permanents must not make the free attack on the player optional.
        let mut large = game.clone();
        for _ in 0..72 {
            put(&mut large, opponent, "Forest", Zone::Battlefield);
        }
        reject(&mut large, Action::FinishAttackers);
        reject(&mut large, attack_walker.clone());
        let mut large_taxed = large.clone();
        put(
            &mut large_taxed,
            player,
            "Prophetic Prism",
            Zone::Battlefield,
        );
        let mut no_tax = large_taxed.clone();
        act(&mut no_tax, Action::FinishAttackers);
        act(&mut large_taxed, attack_walker.clone());
        act(&mut large_taxed, Action::FinishAttackers);
        act(&mut large, attack_player.clone());
        act(&mut large, Action::FinishAttackers);

        let mut tapped = game.clone();
        tapped.state.objects[creature as usize].tapped = true;
        act(&mut tapped, Action::FinishAttackers);

        let mut taxed = game.clone();
        put(&mut taxed, player, "Prophetic Prism", Zone::Battlefield);
        let mut declines_tax = taxed.clone();
        act(&mut declines_tax, Action::FinishAttackers);
        act(&mut taxed, attack_walker.clone());
        act(&mut taxed, Action::FinishAttackers);

        act(&mut game, attack_player);
        act(&mut game, Action::FinishAttackers);
        next_turn(&mut game);
        assert_eq!(game.state.active, player);
        next_turn(&mut game);
        assert_eq!(game.state.active, opponent);
        attackers(&mut game);
        assert!(game.legal_actions().contains(&Action::FinishAttackers));
        act(&mut game, attack_walker);
        act(&mut game, Action::FinishAttackers);
    }
}

#[test]
fn a_required_attacker_that_cannot_attack_alone_needs_an_available_companion() {
    let _rules = fixture_rules::activate(&[(named("Ajani, Caller of the Pride"), &WALKER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let opponent = player.other();
        let walker = source(&mut game, player);
        let required = put(&mut game, opponent, "Pet Sehlat", Zone::Battlefield);
        let companion = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        act(&mut game, announce(walker, 0));
        act(&mut game, target(required));
        finish_targets(&mut game);
        settle(&mut game);
        next_turn(&mut game);
        assert_eq!(game.state.active, opponent);
        attackers(&mut game);

        game.state.objects[companion as usize].tapped = true;
        let mut untapped = game.clone();
        untapped.state.objects[companion as usize].tapped = false;
        reject(&mut game, Action::Attack { card: required });
        act(&mut game, Action::FinishAttackers);

        reject(&mut untapped, Action::FinishAttackers);
        act(&mut untapped, Action::Attack { card: required });
        reject(&mut untapped, Action::FinishAttackers);
        act(&mut untapped, Action::Attack { card: companion });
        act(&mut untapped, Action::FinishAttackers);
    }
}

#[test]
fn strict_loyalty_limit_revalidates_live_and_uses_departure_lki_for_exact_hasty_copies() {
    let _rules = fixture_rules::activate(&[
        (named("Ajani, Caller of the Pride"), &WALKER),
        (named("Prophetic Prism"), &TOKEN_DOUBLER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let walker = source(&mut game, player);
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Graveyard);
        let bear = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        let expensive = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let wrong_type = put(&mut game, player, "Prophetic Prism", Zone::Graveyard);
        let opposing = put(
            &mut game,
            player.other(),
            "Swiftfoot Boots",
            Zone::Graveyard,
        );
        put(&mut game, player, "Prophetic Prism", Zone::Battlefield);

        act(&mut game, announce(walker, 1));
        for illegal in [wrong_type, opposing, expensive] {
            reject(&mut game, target(illegal));
        }
        let mut creature_branch = game.clone();
        act(&mut creature_branch, target(bear));
        finish_targets(&mut creature_branch);
        pass_pair(&mut creature_branch);
        if matches!(
            creature_branch.state.pending,
            Pending::EntryTimestamp { .. }
        ) {
            choose(&mut creature_branch, |action| {
                matches!(action, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut creature_branch);
        let bears = tokens_named(&creature_branch, "Grizzly Bears");
        assert_eq!(bears.len(), 2);
        assert!(
            bears
                .iter()
                .all(|&id| creature_branch.keywords(id).contains(Keywords::HASTE))
        );
        assert_eq!(creature_branch.object_view(bear).zone, Zone::Exile);

        let revision = game.revision();
        let action = target(boots);
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let checkpoint = game.snapshot();
        let mut changed = game.clone();
        act(&mut game, action);
        changed.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), changed.snapshot());
        finish_targets(&mut game);
        finish_targets(&mut changed);

        changed.pay_counters(walker, &Counters::of(CounterKind::Loyalty, 2));
        settle(&mut changed);
        assert_eq!(changed.object_view(boots).zone, Zone::Graveyard);
        assert!(tokens_named(&changed, "Swiftfoot Boots").is_empty());
        changed.restore(&checkpoint).unwrap();
        assert_eq!(
            changed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );

        game.pay_counters(walker, &Counters::of(CounterKind::Loyalty, 1));
        game.move_object(walker, Zone::Exile);
        game.move_object(walker, Zone::Battlefield);
        game.add_counter(walker, CounterKind::Loyalty, 1);
        pass_pair(&mut game);
        if matches!(game.state.pending, Pending::EntryTimestamp { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::ChooseEntryTimestamp { .. })
            });
        }
        settle(&mut game);
        assert_eq!(game.object_view(boots).zone, Zone::Exile);
        let copies = tokens_named(&game, "Swiftfoot Boots");
        assert_eq!(copies.len(), 2);
        for &id in &copies {
            assert!(game.has_subtype(id, "Equipment"));
            assert!(game.keywords(id).contains(Keywords::HASTE));
        }

        // Only the exact created tokens are exiled, including replacement copies.
        let real_boots = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert!(
            copies
                .iter()
                .all(|&id| game.object_view(id).zone != Zone::Battlefield)
        );
        assert_eq!(game.object_view(real_boots).zone, Zone::Battlefield);
    }
}
