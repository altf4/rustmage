//! Opposing activation restrictions and exact layer-six inherited instances.

use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const ADD_COUNTER: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        colored: [0, 0, 0, 1, 0, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[Instruction::PutCounters {
        subject: Subject::Source,
        kind: CounterKind::PlusOne,
        amount: 1,
    }],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const COSTLY_MANA: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ADD_COUNTER.cost
    },
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 2, 0, 0, 0, 0,
    ]))],
    ..ADD_COUNTER
};
const PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ADD_COUNTER],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OpponentActivatedPermanentKindsProhibited(1)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::InheritOpposingCreatureActivationsWithAnyColor],
        },
    ],
    ..CardRules::EMPTY
};
const DONOR: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ADD_COUNTER,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 0, 0, 1],
                ..ADD_COUNTER.cost
            },
            ..ADD_COUNTER
        },
        COSTLY_MANA,
    ],
    ..CardRules::EMPTY
};
const EXTERNAL_GRANT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        ..ADD_COUNTER
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledNontokenCreatureActivation(
            0,
        )],
    }],
    ..CardRules::EMPTY
};

fn ability(game: &Game, provider: CardId, definition: Card, index: u16) -> InheritedAbilityView {
    game.observe(Player::P0)
        .inherited_abilities
        .into_iter()
        .find(|row| {
            row.source.card == provider && row.definition == definition && row.ability == index
        })
        .unwrap()
}

fn announce(row: InheritedAbilityView) -> Action {
    Action::AnnounceInheritedAbility {
        source: row.source,
        slot: row.slot,
        counter_payment: Counters::default(),
    }
}

#[test]
fn prohibition_and_inheritance_follow_real_creature_abilities_and_exact_spending_scope() {
    let provider_card = Card::from_name("Bear Cub").unwrap();
    let donor_card = Card::from_name("Hill Giant").unwrap();
    let grant_card = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (provider_card, &PROVIDER),
        (donor_card, &DONOR),
        (grant_card, &EXTERNAL_GRANT),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, provider_card, Zone::Battlefield);
    let donor = spawn(&mut game, opponent, donor_card, Zone::Battlefield);
    let ally = spawn(&mut game, player, donor_card, Zone::Battlefield);
    game.state.objects[ally as usize].tapped = true;
    let dork = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    spawn(&mut game, opponent, grant_card, Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    let source = game.object_ref(provider);
    let donor_ref = game.object_ref(donor);

    let inherited = game.observe(player).inherited_abilities;
    assert!(
        inherited.iter().any(|row| row.source == source
            && row.donor == donor_ref
            && row.definition == grant_card)
    );
    assert!(inherited.iter().all(|row| row.donor.card != ally));
    let suppress = |branch: &mut Game, recipient| {
        branch.remove_abilities_exact(&[recipient], source, player, AnimationDuration::EndOfTurn);
    };
    let mut muted_donor = game.clone();
    suppress(&mut muted_donor, donor_ref);
    assert!(
        muted_donor
            .observe(player)
            .inherited_abilities
            .iter()
            .all(|row| row.donor != donor_ref)
    );
    let mut transferred = game.clone();
    transferred.change_controller(donor_ref, player);
    assert!(
        transferred
            .observe(player)
            .inherited_abilities
            .iter()
            .all(|row| row.donor != donor_ref)
    );

    let mut opponent_priority = game.clone();
    opponent_priority.state.priority = opponent;
    reject(&mut opponent_priority, Action::TapMana { card: dork });
    assert!(
        opponent_priority
            .legal_actions()
            .contains(&Action::TapMana { card: land })
    );
    let own_donor_ability = Action::AnnounceActivate {
        card: donor,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut opponent_priority, own_donor_ability.clone());
    suppress(&mut opponent_priority, source);
    assert!(
        opponent_priority
            .legal_actions()
            .contains(&Action::TapMana { card: dork })
    );
    assert!(
        opponent_priority
            .legal_actions()
            .contains(&own_donor_ability)
    );

    reject(
        &mut game,
        Action::AnnounceActivate {
            card: provider,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let colorless = announce(ability(&game, provider, donor_card, 1));
    reject(&mut game, colorless);
    let action = announce(ability(&game, provider, donor_card, 0));
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let saved = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    game.move_object(donor, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.counter_count(provider, CounterKind::PlusOne), 1);
}

#[test]
fn inherited_mana_uses_the_copied_color_permission_before_casting() {
    let provider_card = Card::from_name("Bear Cub").unwrap();
    let donor_card = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(provider_card, &PROVIDER), (donor_card, &DONOR)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = spawn(&mut game, player, provider_card, Zone::Battlefield);
    let donor = spawn(&mut game, player.other(), donor_card, Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    let announce_spell = Action::AnnounceCast { card: spell };
    let row = ability(&game, provider, donor_card, 2);
    let mut no_donor = game.clone();
    no_donor.move_object(donor, Zone::Graveyard);
    reject(&mut no_donor, announce_spell.clone());

    reject(&mut game, announce_spell.clone());
    act(
        &mut game,
        Action::AnnounceInheritedMana {
            source: row.source,
            slot: row.slot,
            counter_payment: Counters::default(),
            production: [0, 2, 0, 0, 0, 0],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 1, 0, 0, 0],
        },
    );
    assert!(game.object_view(provider).tapped);
    assert!(!game.object_view(donor).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0, 2, 0, 0, 0, 0]);
    act(&mut game, announce_spell);
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(receipt.payment, [0, 1, 0, 0, 0, 0]);
}
