//! Exact linked exile and self-graveyard casting proofs for Dragons of Tarkir.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const TROVE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        program: &[Instruction::ExileGraveyardLinked(PlayerSet::Targeted)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileWithOneSpellEachTurn],
    }],
    ..CardRules::EMPTY
};

fn linked_spell(game: &Game, source: CardId, spell: CardId) -> Action {
    Action::AnnounceLinkedPaid {
        object: game.object_ref(spell),
        source: game.object_ref(source),
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn linked_land(game: &Game, source: CardId, land: CardId) -> Action {
    Action::PlayLinkedPaidLand {
        object: game.object_ref(land),
        source: game.object_ref(source),
        face: CastFace::Normal,
    }
}

fn install_foreign_entry_link(game: &mut Game) {
    // An opponent-owned return can interrupt cost payment and is why the
    // shared cast path keeps a rollback checkpoint for this announcement.
    let source = put(game, P, "Banishing Light", Zone::Battlefield);
    let prisoner = put(game, Q, "Bear Cub", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        source: game.object_ref(source),
        exiled: game.object_ref(prisoner),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
}

fn fork_action(game: &mut Game, action: Action) {
    let original = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| candidate == &action)
        .unwrap_or_else(|| panic!("missing {action:?}"));
    let mut fork = scenario(P);
    fork.restore(&original).unwrap();
    fork.apply_index(fork.actor().unwrap(), fork.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), original);
    act(game, action);
    assert_eq!(game.snapshot(), fork.snapshot());
}

#[test]
fn a_linked_exile_spell_uses_only_the_selected_troves_quota_and_land_plays_do_not_use_it() {
    let source = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(source, &TROVE)]);
    let mut game = scenario(P);
    let trove = spawn(&mut game, P, source, Zone::Hand);
    let spell = put(&mut game, Q, "Divination", Zone::Graveyard);
    let other = put(&mut game, Q, "Shock", Zone::Graveyard);
    let land = put(&mut game, Q, "Island", Zone::Graveyard);
    let unrelated = put(&mut game, P, "Opt", Zone::Exile);
    let own_grave = put(&mut game, P, "Opt", Zone::Graveyard);

    cast(&mut game, trove, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(own_grave).zone, Zone::Graveyard);
    for id in [spell, other, land] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    let decoy = linked_spell(&game, trove, unrelated);
    reject(&mut game, decoy);
    let naked = Action::AnnounceExile { card: spell };
    reject(&mut game, naked);

    let selection = linked_spell(&game, trove, spell);
    let mut cancelled = game.clone();
    install_foreign_entry_link(&mut cancelled);
    let before = cancelled.snapshot();
    fork_action(&mut cancelled, selection.clone());
    assert!(cancelled.state.cast_rollback.is_some());
    assert!(cancelled.observe(P).source_play_uses.is_empty());
    cancelled.finish_cast_rollback(false);
    assert_eq!(cancelled.snapshot(), before);
    assert_eq!(cancelled.object_view(spell).zone, Zone::Exile);
    assert!(cancelled.legal_actions().contains(&selection));

    let mut land_first = game.clone();
    let land_action = linked_land(&land_first, trove, land);
    fork_action(&mut land_first, land_action);
    assert!(land_first.observe(P).source_play_uses.is_empty());
    assert!(land_first.legal_actions().contains(&selection));

    fork_action(&mut game, selection);
    assert!(game.observe(P).source_play_uses.is_empty());
    pay(&mut game);
    settle(&mut game);
    let used = game.observe(P).source_play_uses;
    assert_eq!(used.len(), 1);
    assert_eq!(used[0].source, game.object_ref(trove));
    assert_eq!(used[0].kind, SourcePlayKind::LinkedExileSpellOnce);
    assert_eq!(used[0].player, Some(P));
    let forbidden = linked_spell(&game, trove, other);
    reject(&mut game, forbidden);

    let land_action = linked_land(&game, trove, land);
    fork_action(&mut game, land_action);
    assert_eq!(game.object_view(land).controller, P);
    assert_eq!(game.object_view(land).owner, Q);
    assert_eq!(game.observe(P).source_play_uses, used);

    let mut independent = game.clone();
    independent.grant_exile_play_permission(P, game.object_ref(other), false);
    act(&mut independent, Action::AnnounceExile { card: other });
    act(
        &mut independent,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    pay(&mut independent);
    assert_eq!(independent.observe(P).source_play_uses, used);

    let mut stolen = game.clone();
    stolen.record_control(game.object_ref(trove), Q, None);
    act(&mut stolen, Action::Pass);
    let opposing_player = linked_spell(&stolen, trove, other);
    fork_action(&mut stolen, opposing_player);
    act(
        &mut stolen,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    pay(&mut stolen);
    assert!(
        stolen
            .observe(Q)
            .source_play_uses
            .iter()
            .any(|row| row.source == used[0].source && row.player == Some(Q))
    );

    game.move_object(trove, Zone::Exile);
    let lost_permission = linked_spell(&game, trove, other);
    reject(&mut game, lost_permission);
}

#[test]
fn one_trove_does_not_spend_a_second_troves_spell_use() {
    let source = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(source, &TROVE)]);
    let mut game = scenario(P);
    let one = spawn(&mut game, P, source, Zone::Hand);
    let two = spawn(&mut game, P, source, Zone::Hand);
    let first = put(&mut game, Q, "Divination", Zone::Graveyard);
    for trove in [one, two] {
        cast(&mut game, trove, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
        settle(&mut game);
        if trove == one {
            put(&mut game, Q, "Divination", Zone::Graveyard);
        }
    }
    let second = game
        .observe(P)
        .objects
        .iter()
        .find(|row| row.id != first && row.zone == Zone::Exile && row.name == "Divination")
        .unwrap()
        .id;
    let first_action = linked_spell(&game, one, first);
    act(&mut game, first_action);
    pay(&mut game);
    settle(&mut game);
    let wrong_source = linked_spell(&game, one, second);
    reject(&mut game, wrong_source);
    let second_action = linked_spell(&game, two, second);
    fork_action(&mut game, second_action);
    pay(&mut game);
    assert_eq!(game.observe(P).source_play_uses.len(), 2);
}

const EXECUTIONER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        self_graveyard_generic_increase: Some(StatValue::Count(CountFilter {
            other: true,
            ..CountFilter::in_your_graveyard(CREATURE_KIND)
        })),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const DISCOUNT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
            source_only: false,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(1),
            turn: CostTurn::Any,
            guard: StepGuard::Always,
        })],
    }],
    ..CardRules::EMPTY
};

#[test]
fn only_the_cards_own_graveyard_permission_charges_for_other_creature_cards() {
    let card = Card::GrizzlyBears;
    let discount = Card::from_name("Mind Stone").unwrap();
    let _rules = fixture_rules::activate(&[(card, &EXECUTIONER), (discount, &DISCOUNT)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, card, Zone::Graveyard);
    let second = spawn(&mut game, P, card, Zone::Graveyard);
    put(&mut game, P, "Hill Giant", Zone::Graveyard);
    put(&mut game, P, "Opt", Zone::Graveyard);
    put(&mut game, Q, "Hill Giant", Zone::Graveyard);
    let hand = spawn(&mut game, P, card, Zone::Hand);
    let own = Action::AnnounceGraveyardAdditionalCosts { card: spell };
    let ordinary = Action::AnnounceCast { card: spell };
    let paid_mana = |game: &Game| game.state.stack.last().unwrap().cast.unwrap().payment;

    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 1];
    reject(&mut game, own.clone());
    reject(&mut game, ordinary.clone());

    let mut from_hand = game.clone();
    cast(&mut from_hand, hand, None);
    assert_eq!(paid_mana(&from_hand), [0, 0, 0, 0, 1, 1]);

    let mut granted = game.clone();
    granted.grant_graveyard_permission(P, game.object_ref(spell), GraveyardCastKind::Cast);
    reject(&mut granted, own.clone());
    fork_action(&mut granted, ordinary);
    pay(&mut granted);
    assert_eq!(paid_mana(&granted), [0, 0, 0, 0, 1, 1]);

    let mut one_other = game.clone();
    one_other.move_object(second, Zone::Exile);
    one_other.state.players[P.index()].mana[5] = 2;
    act(&mut one_other, own.clone());
    pay(&mut one_other);
    assert_eq!(paid_mana(&one_other), [0, 0, 0, 0, 1, 2]);

    game.state.players[P.index()].mana[5] = 2;
    reject(&mut game, own.clone());
    spawn(&mut game, P, discount, Zone::Battlefield);
    fork_action(&mut game, own);
    let payment = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PayCosts { .. }))
        .unwrap();
    fork_action(&mut game, payment);
    assert_eq!(paid_mana(&game), [0, 0, 0, 0, 1, 2]);
    let item = game.state.stack.last().unwrap();
    assert_eq!(item.mana_value(), 2);
    assert_eq!(
        item.cast.unwrap().method,
        CastMethod::GraveyardAdditionalCosts
    );
    assert!(!item.cast.unwrap().exile_on_graveyard);
}

#[test]
fn the_graveyard_surcharge_stays_locked_when_a_mana_payment_adds_a_creature() {
    let card = Card::GrizzlyBears;
    let _rules = fixture_rules::activate(&[(card, &EXECUTIONER)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, card, Zone::Graveyard);
    spawn(&mut game, P, card, Zone::Graveyard);
    let altar = put(&mut game, P, "Ashnod's Altar", Zone::Battlefield);
    let donor = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let donor_before = game.object_ref(donor);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 0];
    let action = Action::AnnounceGraveyardAdditionalCosts { card: spell };
    // A complex mana activation is available manually during payment, but
    // normal spell preview must have an independent ordinary funding path.
    reject(&mut game, action.clone());
    let lands = [
        put(&mut game, P, "Wastes", Zone::Battlefield),
        put(&mut game, P, "Wastes", Zone::Battlefield),
    ];
    install_foreign_entry_link(&mut game);
    let before = game.snapshot();
    act(&mut game, action);
    let mut cancelled = game.clone();
    assert!(cancelled.state.cast_rollback.is_some());
    cancelled.finish_cast_rollback(false);
    assert_eq!(cancelled.snapshot(), before);
    assert_eq!(cancelled.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(cancelled.object_view(donor).reference, donor_before);

    act(
        &mut game,
        Action::AnnounceMana {
            card: altar,
            ability: 0,
            production: [0, 0, 0, 0, 0, 2],
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseAdditionalCost {
            object: donor_before,
        },
    );
    if game.state.announcing.as_ref().is_some_and(|announcement| {
        announcement
            .item
            .source
            .is_some_and(|source| source.id == altar)
    }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    let payment = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PayCosts { .. }))
        .unwrap();
    fork_action(&mut game, payment);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.payment, [0, 0, 0, 0, 1, 2]);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    for land in lands {
        assert!(!game.object_view(land).tapped);
    }
}
