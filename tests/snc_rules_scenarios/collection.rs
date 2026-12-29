use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const COLLECTION_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Vampire"]),
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileEachTopWithCollectionCounter],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayCollectedExileOnceEachTurn],
    }],
    ..CardRules::EMPTY
};

const COPY_LIFETIME_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 3, 0, 0,
        ]))],
    }],
    ..CardRules::EMPTY
};

fn collected_spell(game: &Game, card: CardId, source: ObjectRef) -> Action {
    Action::AnnounceLinkedPaid {
        object: game.object_ref(card),
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn collected_land(game: &Game, card: CardId, source: ObjectRef) -> Action {
    Action::PlayCollectedExileLand {
        object: game.object_ref(card),
        source,
    }
}

#[test]
fn an_older_ability_acquisition_keeps_its_player_and_requires_an_exact_counter() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COLLECTION_PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let enemy = player.other();
        let first = put(&mut game, player, "Hill Giant", Zone::Hand);
        let land = put(&mut game, player, "Mountain", Zone::Library);
        let study = put(&mut game, enemy, "Quick Study", Zone::Library);
        cast(&mut game, first, None);
        settle(&mut game);
        assert_eq!(game.observe(player).collected_exiles.len(), 2);
        for card in [study, land] {
            let object = game.object_ref(card);
            let view = game.observe(enemy);
            let tracked = view
                .collected_exiles
                .iter()
                .find(|row| row.object == object)
                .unwrap();
            assert_eq!(tracked.player, player);
            assert_eq!(game.object_view(card).zone, Zone::Exile);
            assert_eq!(game.counter_count(card, CounterKind::Collection), 1);
        }

        let vampire = put(&mut game, player, "Vampire Nighthawk", Zone::Hand);
        game.move_object(vampire, Zone::Battlefield);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.observe(player).collected_exiles.len(), 4);
        game.move_object(first, Zone::Graveyard);
        let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let provider = game.object_ref(provider);
        let outsider = put(&mut game, player, "Mountain", Zone::Exile);
        game.add_counter(outsider, CounterKind::Collection, 1);
        let untracked = collected_land(&game, outsider, provider);
        reject(&mut game, untracked);
        let play = collected_land(&game, land, provider);
        let spell = collected_spell(&game, study, provider);

        let mut stripped = game.clone();
        stripped.remove_all_counters(study);
        reject(&mut stripped, spell.clone());
        stripped.add_counter(study, CounterKind::Collection, 1);
        assert!(stripped.legal_actions().contains(&spell));

        let mut returned = game.clone();
        returned.move_object(study, Zone::Graveyard);
        returned.move_object(study, Zone::Exile);
        returned.add_counter(study, CounterKind::Collection, 1);
        let reapplied = collected_spell(&returned, study, provider);
        reject(&mut returned, reapplied);

        let mut blanked = game.clone();
        blanked.remove_abilities_exact(&[provider], provider, player, AnimationDuration::Permanent);
        reject(&mut blanked, spell.clone());
        reject(&mut blanked, play.clone());

        let mut independent = game.clone();
        independent.grant_exile_play_permission(player, game.object_ref(study), false);
        act(&mut independent, Action::AnnounceExile { card: study });
        pay(&mut independent);
        assert!(independent.observe(player).source_play_uses.is_empty());
        settle(&mut independent);
        assert!(independent.legal_actions().contains(&play));

        game.state.players[player.index()].mana = [0, 0, 0, 3, 0, 0];
        let before = game.snapshot();
        act(&mut game, spell.clone());
        assert!(game.observe(player).source_play_uses.is_empty());
        let item = &game.state.announcing.as_ref().unwrap().item;
        let purpose = game.purpose_for_item(item);
        let payment =
            cast_origins::payment_requirements(&game, player, purpose, [0, 1, 0, 0, 0, 1], 0);
        assert_eq!((payment.required, payment.generic), ([0, 0, 0, 0, 0, 1], 1));
        let mut lost_flexibility = game.clone();
        lost_flexibility.move_object(provider.card, Zone::Graveyard);
        let payment = cast_origins::payment_requirements(
            &lost_flexibility,
            player,
            purpose,
            [0, 1, 0, 0, 0, 1],
            0,
        );
        assert_eq!((payment.required, payment.generic), ([0, 1, 0, 0, 0, 1], 0));
        pay(&mut game);
        let receipt = game.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(receipt.payment, [0, 0, 0, 3, 0, 0]);
        assert_eq!(
            receipt.color_payment_source,
            Some(CastColorPaymentSource::Collection {
                object: provider,
                ability_origin: None,
            })
        );
        let used = game.observe(player).source_play_uses;
        assert_eq!((used[0].source, used[0].player), (provider, Some(player)));
        settle(&mut game);
        reject(&mut game, play);
        game.restore(&before).unwrap();
        assert!(game.legal_actions().contains(&spell));
    }
}

#[test]
fn each_provider_tracks_its_own_use_for_each_controller_in_the_same_turn() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COLLECTION_PROVIDER)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = game.object_ref(provider);
    let other = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let other = game.object_ref(other);
    let enemy_spell = put(&mut game, enemy, "Quick Study", Zone::Library);
    game.exile_each_top_with_collection_counter(enemy);
    let land = put(&mut game, player, "Island", Zone::Library);
    let spell = put(&mut game, enemy, "Quick Study", Zone::Library);
    game.exile_each_top_with_collection_counter(player);

    let land_play = collected_land(&game, land, first);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == land_play)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, land_play);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    let spent = collected_spell(&game, spell, first);
    let available = collected_spell(&game, spell, other);
    reject(&mut game, spent.clone());
    assert!(game.legal_actions().contains(&available));

    game.record_control(first, enemy, None);
    game.state.priority = enemy;
    reject(&mut game, spent.clone());
    let from_their_ability = collected_spell(&game, enemy_spell, first);
    act(&mut game, from_their_ability);
    pay(&mut game);
    let uses = game.observe(enemy).source_play_uses;
    assert_eq!(uses.iter().filter(|row| row.source == first).count(), 2);
    assert!(uses.iter().any(|row| row.player == Some(player)));
    assert!(uses.iter().any(|row| row.player == Some(enemy)));
    settle(&mut game);
    assert_eq!(game.object_view(enemy_spell).zone, Zone::Graveyard);
    game.record_control(first, player, None);
    game.state.priority = player;
    reject(&mut game, spent.clone());
    assert!(game.legal_actions().contains(&available));

    game.finish_cleanup();
    game.state.priority = player;
    game.state.players[player.index()].mana = [8; 6];
    assert!(game.observe(player).source_play_uses.is_empty());
    assert_ne!(game.state.active, player);
    assert!(game.legal_actions().contains(&spent));
}

#[test]
fn a_new_copy_ability_gets_a_fresh_use_and_its_own_color_payment_receipt() {
    let mana_source = Card::from_name("Hedron Archive").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &COLLECTION_PROVIDER),
        (mana_source, &COPY_LIFETIME_MANA),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let provider = game.object_ref(provider);
    let donor = spawn(&mut game, player, mana_source, Zone::Battlefield);
    let donor = game.object_ref(donor);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let remains = put(&mut game, player.other(), "Quick Study", Zone::Library);
    game.exile_each_top_with_collection_counter(player);
    let study = put(&mut game, player.other(), "Quick Study", Zone::Library);
    game.exile_each_top_with_collection_counter(player);
    let land_play = collected_land(&game, land, provider);
    act(&mut game, land_play);
    let study_cast = collected_spell(&game, study, provider);
    reject(&mut game, study_cast.clone());

    game.apply_temporary_copy(
        provider,
        CopyRecipe::new(Card::HillGiant),
        CopyDeadline::WhileSource { source: donor },
    );
    let copied_origin = game.copy_ability_origin(provider).unwrap();
    assert_eq!(game.object_ref(provider.card), provider);

    // Red from the donor cannot pay for this blue card when the donor's
    // sacrifice simultaneously removes the selected copied permission.
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, study_cast.clone());
    let red = [0, 0, 0, 3, 0, 0];
    game.state.players[player.index()].mana = red;
    act(&mut game, study_cast);
    let receipt = CastColorPaymentSource::Collection {
        object: provider,
        ability_origin: Some(copied_origin),
    };
    assert_eq!(
        game.state
            .announcing
            .as_ref()
            .unwrap()
            .item
            .cast
            .unwrap()
            .color_payment_source,
        Some(receipt)
    );
    let saved = game.snapshot();
    let mut no_longer_copied = game.clone();
    no_longer_copied.move_object(donor.card, Zone::Graveyard);
    assert!(no_longer_copied.copy_ability_origin(provider).is_none());
    reject(&mut no_longer_copied, Action::PayCosts { payment: red });
    no_longer_copied.state.players[player.index()].mana = [0, 3, 0, 0, 0, 0];
    pay(&mut no_longer_copied);
    assert_eq!(
        no_longer_copied
            .observe(player)
            .source_play_uses
            .iter()
            .map(|row| row.ability_origin)
            .collect::<Vec<_>>(),
        [None, Some(copied_origin)]
    );

    game.restore(&saved).unwrap();
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().cast.unwrap().payment, red);
    settle(&mut game);
    game.move_object(donor.card, Zone::Graveyard);
    game.state.players[player.index()].mana = [8; 6];
    let restored = collected_spell(&game, remains, provider);
    reject(&mut game, restored);
}
