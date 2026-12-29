//! Mana grant layers, spending restrictions and exact subtype discounts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const SHIP: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed(COLORLESS),
            quality: &ManaQuality {
                restriction: ManaRestriction::ArtifactSpellOrArtifactActivation,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

const GENERIC_DRAW: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::draw(1)],
    sorcery: false,
    once_per_turn: false,
};

const NONARTIFACT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[GENERIC_DRAW],
    ..CardRules::EMPTY
};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn ship_mana(card: CardId) -> Action {
    Action::ActivateMana {
        card,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: COLORLESS,
    }
}

#[test]
fn freya_crescent_can_pay_to_equip_but_not_to_attach_for_two_red() {
    let p = Player::P0;
    let mut game = scenario(p);
    let freya = put(&mut game, p, "Freya Crescent", Zone::Battlefield);
    let collar = put(&mut game, p, "Sparring Collar", Zone::Battlefield);
    let attach = Action::AnnounceActivate {
        card: collar,
        ability: 1,
        counter_payment: Counters::default(),
    };
    let red = [0, 0, 0, 1, 0, 0];
    game.state.players[p.index()].mana = red;
    reject(&mut game, attach.clone());
    act(
        &mut game,
        Action::ActivateMana {
            card: freya,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: red,
        },
    );
    reject(&mut game, attach.clone());
    assert!(game.legal_actions().contains(&activate(collar)));

    // Two unrestricted red mana can pay the distinct attachment cost.
    game.state.players[p.index()].mana[3] += 1;
    act(&mut game, attach);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(freya),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(collar).attached_to,
        Some(game.object_ref(freya))
    );
    assert_eq!(game.state.players[p.index()].mana, red);
}

#[test]
fn artifact_and_artifact_source_restrictions_distinguish_cycling_from_equip() {
    let player = Player::P0;
    for (name, amount, from_hand) in [
        ("Cargo Ship", 1, true),
        ("Dalakos, Crafter of Wonders", 2, false),
        ("Renowned Weaponsmith", 2, false),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let boulder = put(&mut game, player, "Runaway Boulder", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2 - amount];
        let cycle = activate(boulder);
        assert_eq!(game.legal_actions().contains(&cycle), from_hand, "{name}");
        act(
            &mut game,
            Action::ActivateMana {
                card: source,
                ability: 0,
                production: [0, 0, 0, 0, 0, amount],
                payment: [0; 6],
                counter_payment: Counters::default(),
            },
        );
        assert!(game.legal_actions().contains(&activate(boots)));
        if from_hand {
            act(&mut game, cycle);
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.object_view(boulder).zone, Zone::Graveyard);
            assert_eq!(game.hand_count(player), 1);
        } else {
            reject(&mut game, cycle);
            assert_eq!(
                game.observe(player).mana_lots[0].restriction,
                ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation
            );
        }
    }
}

#[test]
fn cargo_mana_pays_only_for_artifact_spells_and_abilities_of_artifacts() {
    let ship = Card::from_name("Cargo Ship").unwrap();
    let bear = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(ship, &SHIP), (bear, &NONARTIFACT)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    let source = spawn(&mut parent, player, ship, Zone::Battlefield);
    let bearer = spawn(&mut parent, player, bear, Zone::Battlefield);
    let boots = put(&mut parent, player, "Swiftfoot Boots", Zone::Battlefield);
    let artifact = put(&mut parent, player, "Swiftfoot Boots", Zone::Hand);
    let giant = put(&mut parent, player, "Hill Giant", Zone::Hand);

    parent.state.players[player.index()].mana = [0, 0, 0, 1, 0, 2];
    reject(&mut parent, Action::AnnounceCast { card: giant });
    parent.state.players[player.index()].mana = COLORLESS;
    let mut cast_branch = parent.clone();
    act(&mut cast_branch, Action::AnnounceCast { card: artifact });
    act(&mut cast_branch, ship_mana(source));
    pay(&mut cast_branch);
    settle(&mut cast_branch);
    assert_eq!(cast_branch.object_view(artifact).zone, Zone::Battlefield);
    assert_eq!(cast_branch.state.players[player.index()].mana, [0; 6]);

    parent.state.players[player.index()].mana = [0; 6];
    reject(&mut parent, activate(bearer));
    act(&mut parent, ship_mana(source));
    assert_eq!(parent.state.players[player.index()].mana, COLORLESS);
    assert_eq!(
        parent.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::ArtifactSpellOrArtifactActivation
    );
    reject(&mut parent, activate(bearer));
    act(&mut parent, activate(boots));
    act(
        &mut parent,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    if parent.legal_actions().contains(&Action::FinishTargets) {
        act(&mut parent, Action::FinishTargets);
    }
    pay(&mut parent);
    settle(&mut parent);
    assert_eq!(
        parent.object_view(boots).attached_to,
        Some(parent.object_ref(bearer))
    );
    assert_eq!(parent.state.players[player.index()].mana, [0; 6]);
}

const REALM_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::tap_mana(
        ManaRecipients::OtherControlled,
        ManaProduction::any_color(1),
    )],
}];
const REALM: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: REALM_GROUP,
    ..CardRules::EMPTY
};

#[test]
fn realm_grants_fundable_mana_to_other_permanents_through_ability_layers() {
    let realm = Card::from_name("A Realm Reborn").unwrap();
    let _rules = fixture_rules::activate(&[(realm, &REALM)]);
    let player = Player::P0;
    let mut parent = scenario(player);
    let grantor = spawn(&mut parent, player, realm, Zone::Battlefield);
    let artifact = put(&mut parent, player, "Swiftfoot Boots", Zone::Battlefield);
    let creature = put(&mut parent, player, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(
        &mut parent,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let shock = put(&mut parent, player, "Shock", Zone::Hand);
    parent.state.objects[creature as usize].summoning_sick = true;
    parent.state.players[player.index()].mana = [0; 6];
    let provider = parent.object_ref(grantor);
    let tap = |card| Action::TapGrantedMana {
        card,
        grantor: provider,
        production: RED,
    };
    for disallowed in [grantor, creature, opponent] {
        reject(&mut parent, tap(disallowed));
    }
    let artifact_ref = parent.object_ref(artifact);
    let mut removed = parent.clone();
    removed.remove_abilities_exact(
        &[artifact_ref],
        provider,
        player,
        AnimationDuration::EndOfTurn,
    );
    reject(&mut removed, tap(artifact));
    reject(&mut removed, Action::AnnounceCast { card: shock });
    let mut departed = parent.clone();
    departed.move_object(grantor, Zone::Graveyard);
    reject(&mut departed, tap(artifact));

    act(&mut parent, Action::AnnounceCast { card: shock });
    act(
        &mut parent,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if parent.legal_actions().contains(&Action::FinishTargets) {
        act(&mut parent, Action::FinishTargets);
    }
    let revision = parent.revision();
    let index = parent
        .legal_actions()
        .iter()
        .position(|action| *action == tap(artifact))
        .unwrap();
    let mut indexed = parent.clone();
    act(&mut parent, tap(artifact));
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(parent.snapshot(), indexed.snapshot());
    for branch in [&mut parent, &mut indexed] {
        assert!(branch.object_view(artifact).tapped);
        assert_eq!(branch.state.players[player.index()].mana, RED);
        pay(branch);
        settle(branch);
        assert_eq!(branch.state.players[player.other().index()].life, 18);
    }
    assert_eq!(parent.snapshot(), indexed.snapshot());
}

const TOWN: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 1, 0],
            generic: 5,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        ..GENERIC_DRAW
    }],
    extras: &CardExtras {
        activation_other_subtype_discounts: &[(0, "Town")],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn town_discount_uses_other_controlled_towns_in_projection_and_payment() {
    let balamb = Card::from_name("Balamb Garden, SeeD Academy // Balamb Garden, Airborne").unwrap();
    let _rules = fixture_rules::activate(&[(balamb, &TOWN)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, balamb, Zone::Battlefield);
    let foreign = put(
        &mut game,
        player.other(),
        "Vector, Imperial Capital",
        Zone::Battlefield,
    );
    game.state.objects[foreign as usize].tapped = true;
    let available = [0, 1, 0, 0, 1, 4];
    game.state.players[player.index()].mana = available;
    assert!(game.has_subtype(source, "Town"));
    reject(&mut game, activate(source));
    let other = put(
        &mut game,
        player,
        "Vector, Imperial Capital",
        Zone::Battlefield,
    );
    game.state.objects[other as usize].tapped = true;
    let drawn = game.state.players[player.index()].cards_drawn_this_turn;
    act(&mut game, activate(source));
    assert_eq!(game.observe(player).payment_request.unwrap().generic, 4);
    pay(&mut game);
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].cards_drawn_this_turn,
        drawn + 1
    );
}

const ARTIFACT_FUEL: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::Sacrifice,
    filter: SacrificeFilter::ARTIFACT,
};
const ARTIFACT_FUEL_MANA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            additional: Some(ARTIFACT_FUEL),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::SacrificeManaValue(ChoiceColor::Red),
            quality: &ManaQuality {
                restriction: ManaRestriction::ArtifactSpellOrBattlefieldArtifactActivation,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        ..GENERIC_DRAW
    }],
    ..CardRules::EMPTY
};
const OFF_BATTLEFIELD_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        ..GENERIC_DRAW
    }],
    ..CardRules::EMPTY
};

fn announce_fuel_mana(card: CardId) -> Action {
    Action::AnnounceMana {
        card,
        ability: 0,
        production: [0; 6],
        counter_payment: Counters::default(),
    }
}

fn choose_fuel(game: &mut Game, artifact: ObjectRef) {
    act(game, Action::ChooseAdditionalCost { object: artifact });
    if matches!(game.state.pending, Pending::PayCosts { .. })
        && game
            .state
            .announcing
            .as_ref()
            .is_some_and(|a| matches!(a.item.kind, StackKind::ActivatedAbility { .. }))
    {
        pay(game);
    }
}

#[test]
fn one_scaled_cost_cold_artifact_payment_filters_the_exact_fuel_and_replays_its_receipt() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ARTIFACT_FUEL_MANA)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let large = put(&mut game, player, "Meteor Golem", Zone::Battlefield);
        let small = put(&mut game, player, "Short Bow", Zone::Battlefield);
        let foreign = put(&mut game, opponent, "Meteor Golem", Zone::Battlefield);
        let spell = put(&mut game, player, "Hedron Archive", Zone::Hand);
        let nonartifact = put(&mut game, player, "Hill Giant", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];

        reject(&mut game, Action::AnnounceCast { card: nonartifact });
        reject(&mut game, Action::AnnounceCast { card: spell });
        let before_mana = game.state.clone();
        act(&mut game, announce_fuel_mana(source));
        for invalid in [foreign, source] {
            let object = game.object_ref(invalid);
            reject(&mut game, Action::ChooseAdditionalCost { object });
        }
        let mut short = game.clone();
        let cheap = short.object_ref(small);
        choose_fuel(&mut short, cheap);
        reject(&mut short, Action::AnnounceCast { card: spell });
        let large = game.object_ref(large);
        let action = Action::ChooseAdditionalCost { object: large };
        let checkpoint = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut recorded = game.clone();
        act(&mut recorded, action.clone());
        recorded.state.cast_rollback = Some(Box::new(cast_rollback::CastRollback::new(
            before_mana,
            player,
            spell,
        )));
        record_mana_receipt(&mut recorded, Action::PayCosts { payment: [0; 6] });
        let mut indexed = game.clone();
        indexed.apply_index(player, revision, index).unwrap();
        if matches!(indexed.state.pending, Pending::PayCosts { .. })
            && indexed
                .state
                .announcing
                .as_ref()
                .is_some_and(|a| matches!(a.item.kind, StackKind::ActivatedAbility { .. }))
        {
            pay(&mut indexed);
        }
        choose_fuel(&mut game, large);
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(
            indexed.apply_index(player, revision, index),
            Err(Error::StaleRevision)
        );

        let receipt = recorded
            .state
            .cast_rollback
            .as_ref()
            .unwrap()
            .events
            .last()
            .unwrap();
        assert_eq!(receipt.production, [0, 0, 0, 7, 0, 0]);
        let cast_rollback_mana::ManaEventKind::Activated { additional, .. } = &receipt.kind else {
            panic!("expected exact mana activation receipt");
        };
        assert_eq!(
            *additional,
            Some((ARTIFACT_FUEL, additional_costs::ManaCostObjects::One(large)))
        );
        assert_eq!(game.object_view(large.card).zone, Zone::Graveyard);
        assert!(game.object_view(source).tapped);
        let mut rollback = recorded.clone();
        let mut discard_mana = recorded;
        rollback.finish_cast_rollback(false);
        discard_mana.finish_cast_rollback(false);
        act(&mut rollback, Action::ChooseManaRollback { keep: true });
        act(
            &mut discard_mana,
            Action::ChooseManaRollback { keep: false },
        );
        assert_eq!(rollback.object_view(spell).zone, Zone::Hand);
        assert_eq!(rollback.object_view(large.card).zone, Zone::Graveyard);
        assert_eq!(
            rollback.state.players[player.index()].mana,
            [0, 0, 0, 7, 0, 0]
        );
        assert_eq!(discard_mana.object_view(large.card).zone, Zone::Battlefield);
        assert!(!discard_mana.object_view(source).tapped);
        assert_eq!(discard_mana.state.players[player.index()].mana, [0; 6]);
        act(&mut game, Action::AnnounceCast { card: spell });
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Battlefield);
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 3, 0, 0]);
    }
}

#[test]
fn one_scaled_cost_uses_copiable_mana_value_even_when_replaced_and_limits_activation_to_artifacts()
{
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ARTIFACT_FUEL_MANA),
        (
            Card::from_name("Hedron Archive").unwrap(),
            &OFF_BATTLEFIELD_ARTIFACT,
        ),
        (Card::from_name("Bear Cub").unwrap(), &NONARTIFACT),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let artifact = game.object_ref(artifact);
    let golem = Card::from_name("Meteor Golem").unwrap();
    game.apply_temporary_copy(artifact, CopyRecipe::new(golem), CopyDeadline::EndOfTurn);
    let off_battlefield = put(&mut game, player, "Hedron Archive", Zone::Graveyard);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Rest in Peace",
        Zone::Battlefield,
    );
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, announce_fuel_mana(source));
    choose_fuel(&mut game, artifact);
    assert_eq!(game.object_view(artifact.card).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 7, 0, 0]);
    assert_eq!(
        game.observe(player).mana_lots[0].restriction,
        ManaRestrictionView::ArtifactSpellOrBattlefieldArtifactActivation
    );

    reject(&mut game, activate(off_battlefield));
    reject(&mut game, activate(bear));
    act(&mut game, activate(boots));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(boots).attached_to,
        Some(game.object_ref(bear))
    );
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 6, 0, 0]);
}

#[test]
fn one_scaled_cost_allows_zero_mana_output_without_opening_a_second_mana_choice() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &ARTIFACT_FUEL_MANA)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let token = game.state.objects.len() as CardId;
    let treasure = Card::from_name("@token/b60f6cd3b44b22bd289fe4e2").unwrap();
    game.create_tokens(player, treasure, 1, false);
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, announce_fuel_mana(source));
    let token = game.object_ref(token);
    choose_fuel(&mut game, token);
    assert!(!game.on_battlefield(token.card));
    assert!(game.object_view(source).tapped);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(game.observe(player).mana_lots.is_empty());
}
