//! Exact receipts from authored white and colorless Rivals permanents.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn select(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}
fn announce(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}
fn equip(game: &mut Game, source: CardId, recipient: CardId) {
    announce(game, source, 0);
    select(game, Target::Card(recipient));
    pay(game);
    settle(game);
}
fn can_announce(game: &Game, card: CardId, ability: u16) -> bool {
    game.legal_actions().into_iter().any(|action| {
        matches!(action, Action::AnnounceActivate { card: id, ability: slot, .. } if id == card && slot == ability)
    })
}

#[test]
fn awakened_amalgam_counts_own_distinct_live_land_names_in_every_zone() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Awakened Amalgam", Zone::Hand);
    for name in ["Forest", "Forest", "Zhalfirin Void", "Memorial to Folly"] {
        put(&mut game, player, name, Zone::Battlefield);
    }
    let opposing = put(&mut game, player.other(), "Island", Zone::Battlefield);
    assert_eq!(game.stats(source), Stats::from(3));
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(game.stats(source), Stats::from(3));
    game.record_control(game.object_ref(opposing), player, None);
    game.refresh_controllers_after(None);
    assert_eq!(game.stats(source), Stats::from(4));
    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.stats(source), Stats::from(4));
}

#[test]
fn baffling_end_exiles_permanently_and_gives_the_opponent_the_actual_trample_token() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Baffling End", Zone::Hand);
    let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let small = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    for id in [friend, large] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    select(&mut game, Target::Card(small));
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Exile);
    let destroy = put(&mut game, player, "Disenchant", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(source)));
    pass_pair(&mut game);
    select(&mut game, Target::Player(opponent));
    settle(&mut game);
    assert_eq!(game.object_view(small).zone, Zone::Exile);
    let token = game.controlled_token_ids(opponent).next().unwrap();
    assert_eq!(game.object_view(token).card, Card::from_catalogue_id(12307));
    assert!(game.object_view(token).keywords.contains(Keywords::TRAMPLE));
    assert_eq!(game.stats(token), Stats::from(3));
}

#[test]
fn bishops_attack_uses_current_exiled_power_and_any_vampire_target() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Bishop of Binding", Zone::Hand);
    let bound = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let recipient = put(
        &mut game,
        player.other(),
        "Vampire Sovereign",
        Zone::Battlefield,
    );
    let original = game.stats(recipient);
    game.add_counter(bound, CounterKind::PlusOne, 2);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    select(&mut game, Target::Card(bound));
    settle(&mut game);
    assert_eq!(game.object_view(bound).zone, Zone::Exile);
    game.state.objects[source as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);
    select(&mut game, Target::Card(recipient));
    let mut returned = game.clone();
    returned.move_object(source, Zone::Hand);
    settle(&mut returned);
    assert_eq!(returned.stats(recipient), original);
    assert_eq!(returned.object_view(bound).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(
        game.stats(recipient),
        Stats {
            power: original.power + 3,
            toughness: original.toughness + 3
        }
    );
}

#[test]
fn hook_keeps_the_new_bearer_and_destroys_the_old_one_while_harness_grants_haste() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hook = put(&mut game, player, "Captain's Hook", Zone::Battlefield);
    let harness = put(&mut game, player, "Strider Harness", Zone::Battlefield);
    let former = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let next = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    equip(&mut game, hook, former);
    assert!(game.object_view(former).has_subtype("Pirate"));
    assert!(game.object_view(former).has_subtype("Bear"));
    assert!(game.object_view(former).keywords.contains(Keywords::MENACE));
    assert_eq!(game.stats(former).power, 4);
    equip(&mut game, hook, next);
    assert_eq!(game.object_view(former).zone, Zone::Graveyard);
    assert_eq!(
        game.object_view(hook).attached_to,
        Some(game.object_ref(next))
    );
    equip(&mut game, harness, next);
    assert!(game.object_view(next).keywords.contains(Keywords::HASTE));
    assert_eq!(
        game.stats(next),
        Stats {
            power: 5,
            toughness: 3
        }
    );
}

#[test]
fn cleansing_ray_modes_and_squires_devotion_keep_their_targets_separate() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let recipient = put(&mut game, opponent, "Vampire Sovereign", Zone::Battlefield);
    let wrong = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Squire's Devotion", Zone::Hand);
    let first = put(&mut game, player, "Cleansing Ray", Zone::Hand);
    let second = put(&mut game, player, "Cleansing Ray", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(recipient))
    );
    assert!(
        game.object_view(recipient)
            .keywords
            .contains(Keywords::LIFELINK)
    );
    assert_eq!(
        game.stats(recipient),
        Stats {
            power: 4,
            toughness: 5
        }
    );
    let token = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(game.object_view(token).card, Card::from_catalogue_id(5575));
    for (spell, mode, id) in [(first, 1, aura), (second, 0, recipient)] {
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
        select(&mut game, Target::Card(id));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(token).zone, Zone::Battlefield);
}

#[test]
fn forerunner_reveals_a_vampire_on_top_and_boosts_a_creature_on_another_entry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Forerunner of the Legion", Zone::Hand);
    let prey = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let chosen = put(&mut game, player, "Vampire Sovereign", Zone::Library);
    let bonus = put(&mut game, player, "Martyr of Dusk", Zone::Hand);
    let land = put(&mut game, player, "Swamp", Zone::Library);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    reject(&mut game, Action::ChooseSearch { card: land });
    act(&mut game, Action::ChooseSearch { card: chosen });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    assert_eq!(game.top_library_card(player), Some(chosen));
    cast(&mut game, bonus, None);
    pass_pair(&mut game);
    select(&mut game, Target::Card(prey));
    settle(&mut game);
    assert_eq!(game.stats(prey), Stats::from(3));
}

#[test]
fn a_relic_earns_blessing_before_its_sacrifice_and_pride_counts_permanents_at_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let relic = put(&mut game, player, "Orazca Relic", Zone::Battlefield);
    for _ in 0..8 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    let land = put(&mut game, player, "Forest", Zone::Hand);
    assert!(!can_announce(&game, relic, 1));
    let mut mana = game.clone();
    let before = mana.observe(player).players[player.index()].mana[5];
    choose(
        &mut mana,
        |action| matches!(action, Action::ActivateMana { card, ability: 0, .. } if *card == relic),
    );
    assert_eq!(
        mana.observe(player).players[player.index()].mana[5],
        before + 1
    );

    act(&mut game, Action::PlayLand { card: land });
    assert!(game.observe(player).players[player.index()].citys_blessing);
    let draw = game.top_library_card(player).unwrap();
    announce(&mut game, relic, 1);
    pay(&mut game);
    assert_eq!(game.object_view(relic).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.observe(player).players[player.index()].life, 23);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);

    let mut independent = scenario(player);
    let pride = put(&mut independent, player, "Pride of Conquerors", Zone::Hand);
    let our = put(&mut independent, player, "Bear Cub", Zone::Battlefield);
    let their = put(
        &mut independent,
        player.other(),
        "Bear Cub",
        Zone::Battlefield,
    );
    for _ in 0..9 {
        put(&mut independent, player, "Forest", Zone::Battlefield);
    }
    assert!(!independent.observe(player).players[player.index()].citys_blessing);
    cast(&mut independent, pride, None);
    settle(&mut independent);
    assert!(independent.observe(player).players[player.index()].citys_blessing);
    assert_eq!(independent.stats(our), Stats::from(4));
    assert_eq!(independent.stats(their), Stats::from(2));
}

#[test]
fn paladin_of_atonement_remembers_gross_life_loss_and_departure_toughness() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let paladin = put(&mut game, player, "Paladin of Atonement", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let revitalize = put(&mut game, player, "Revitalize", Zone::Hand);
    let removal = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player)));
    settle(&mut game);
    cast(&mut game, revitalize, None);
    settle(&mut game);
    assert_eq!(game.observe(player).players[player.index()].life, 21);
    game.begin_step(Step::End);
    game.give_priority();
    pass_pair(&mut game);
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.state.step, Step::Upkeep);
    settle(&mut game);
    assert_eq!(game.stats(paladin), Stats::from(2));
    game.state.players[opponent.index()].mana = [8; 6];
    cast(&mut game, removal, Some(Target::Card(paladin)));
    settle(&mut game);
    assert_eq!(game.object_view(paladin).zone, Zone::Graveyard);
    assert_eq!(game.observe(player).players[player.index()].life, 23);
}

#[test]
fn radiant_destiny_and_ascend_change_only_the_correct_recipients() {
    let player = Player::P0;
    let mut game = scenario(player);
    let destiny = put(&mut game, player, "Radiant Destiny", Zone::Hand);
    let aspirant = put(&mut game, player, "Skymarcher Aspirant", Zone::Battlefield);
    let sentry = put(&mut game, player, "Snubhorn Sentry", Zone::Battlefield);
    let flying = put(&mut game, player, "Sun-Crested Pterodon", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let enemy = put(
        &mut game,
        player.other(),
        "Vampire of the Dire Moon",
        Zone::Battlefield,
    );
    for _ in 0..5 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    cast(&mut game, destiny, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Vampire").unwrap()),
        },
    );
    assert_eq!(
        game.stats(aspirant),
        Stats {
            power: 3,
            toughness: 2
        }
    );
    assert_eq!(game.stats(enemy), Stats::from(1));
    assert!(
        !game
            .object_view(aspirant)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert!(
        !game
            .object_view(aspirant)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert!(
        game.object_view(flying)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert_eq!(game.stats(sentry).power, 0);
    act(&mut game, Action::PlayLand { card: land });
    assert!(game.observe(player).players[player.index()].citys_blessing);
    assert!(
        game.object_view(aspirant)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert!(
        !game
            .object_view(enemy)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    assert_eq!(game.stats(sentry).power, 3);
    game.move_object(sentry, Zone::Graveyard);
    assert!(
        game.object_view(aspirant)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert!(
        !game
            .object_view(flying)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
}

#[test]
fn gravestone_blocks_targets_then_exiles_both_yards_and_draws() {
    let player = Player::P0;
    let mut game = scenario(player);
    let stone = put(&mut game, player, "Silent Gravestone", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    let recovery = put(&mut game, player, "Soul Salvage", Zone::Hand);
    let draw = game.top_library_card(player).unwrap();
    let announce_recovery = Action::AnnounceCast { card: recovery };
    let mut no_stone = game.clone();
    no_stone.move_object(stone, Zone::Exile);
    act(&mut no_stone, announce_recovery.clone());
    act(&mut game, announce_recovery);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    announce(&mut game, stone, 0);
    pay(&mut game);
    settle(&mut game);
    for id in [stone, ally, enemy] {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
}

#[test]
fn slaughter_uses_signed_power_and_waits_for_the_other_seats_choice() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Slaughter the Strong", Zone::Hand);
    let giant = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let negative = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[negative as usize].growth.power = -3;
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    for id in [giant, bear] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseEffectObject { object });
    }
    reject(&mut game, Action::FinishEffectChoice);
    let object = game.object_ref(negative);
    act(&mut game, Action::ChooseEffectObject { object });
    if game.actor() == Some(player) {
        act(&mut game, Action::FinishEffectChoice);
    }
    assert_eq!(game.actor(), Some(player.other()));
    assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    for id in [giant, bear, negative] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn temple_altisaur_caps_only_other_controlled_dinosaurs() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Temple Altisaur", Zone::Battlefield);
    let ally = put(&mut game, player, "Snubhorn Sentry", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Snubhorn Sentry",
        Zone::Battlefield,
    );
    for (id, expected) in [(source, 2), (ally, 1), (enemy, 2)] {
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(id)));
        pass_pair(&mut game);
        if matches!(game.state.pending, Pending::Replacement { .. }) {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::ChooseReplacement { .. }
                        | Action::ChooseResolvedDamageReplacement { .. }
                )
            });
        }
        settle(&mut game);
        assert_eq!(game.object_view(id).damage, expected);
    }
}

#[test]
fn immortal_sun_bans_loyalty_discounts_spells_and_adds_a_draw_and_friendly_bonus() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let sun = put(&mut game, player, "The Immortal Sun", Zone::Battlefield);
    let walker = put(
        &mut game,
        player,
        "Jace, Wielder of Mysteries",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    assert!(!can_announce(&game, walker, 0));
    assert_eq!(game.stats(ally), Stats::from(3));
    assert_eq!(game.stats(enemy), Stats::from(2));
    let mut absent = game.clone();
    absent.move_object(sun, Zone::Exile);
    assert!(can_announce(&absent, walker, 0));
    for world in [&mut game, &mut absent] {
        world.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    }
    reject(&mut absent, Action::AnnounceCast { card: spell });
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 2);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.hand_count(player), 4);
}

const OWNED_DETACHMENT_EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EquippedAttacks,
            &[Instruction::PreventNextControllerUntap(Subject::Attached)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesUnattachedFromPermanent,
            &[Instruction::SacrificePermanentSubject(Subject::Event)],
        ),
    ],
    activated: &[ActivatedAbility::equip(ManaCost::with_symbols(2, &[]))],
    ..CardRules::EMPTY
};

#[test]
fn detachment_sacrifices_only_the_exact_permanent_still_controlled_by_the_trigger_controller() {
    let definition = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &OWNED_DETACHMENT_EQUIPMENT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let equipment = spawn(&mut game, player, definition, Zone::Battlefield);
        let former = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let next = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let destroy = put(&mut game, player, "Disenchant", Zone::Hand);
        let blink = put(&mut game, player, "Cloudshift", Zone::Hand);
        equip(&mut game, equipment, former);
        let exact = game.object_ref(former);
        assert_eq!(
            game.stats(former),
            Stats {
                power: 5,
                toughness: 5
            }
        );

        let mut stolen = game.clone();
        stolen.change_controller(exact, player.other());
        equip(&mut stolen, equipment, next);
        assert!(stolen.on_battlefield(former));

        let mut returned = game.clone();
        cast(&mut returned, destroy, Some(Target::Card(equipment)));
        pass_pair(&mut returned);
        assert_eq!(returned.object_view(equipment).zone, Zone::Graveyard);
        assert_eq!(returned.state.stack.len(), 1);
        assert!(returned.state.stack[0].targets.is_empty());
        cast(&mut returned, blink, Some(Target::Card(former)));
        settle(&mut returned);
        assert!(returned.on_battlefield(former));
        assert_ne!(returned.object_ref(former), exact);

        equip(&mut game, equipment, next);
        assert_eq!(game.object_view(former).zone, Zone::Graveyard);
        assert_eq!(
            game.object_view(equipment).attached_to,
            Some(game.object_ref(next))
        );
    }
}

#[test]
fn the_declared_equipment_bearer_misses_only_its_next_controllers_untap() {
    let definition = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &OWNED_DETACHMENT_EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let equipment = spawn(&mut game, player, definition, Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let exact = game.object_ref(bearer);
    equip(&mut game, equipment, bearer);
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: bearer });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.observe(player).next_controller_untap_locks, [exact]);
    game.finish_cleanup();
    game.finish_cleanup();
    assert_eq!(game.state.active, player);
    assert!(game.object_view(bearer).tapped);
    assert!(game.observe(player).next_controller_untap_locks.is_empty());

    game.finish_cleanup();
    game.finish_cleanup();
    assert_eq!(game.state.active, player);
    assert!(!game.object_view(bearer).tapped);
}

#[test]
fn attached_attack_observers_do_not_cross_scan_unrelated_declarations() {
    let definition = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &OWNED_DETACHMENT_EQUIPMENT)]);
    let player = Player::P0;
    for (providers, attackers) in [(8, 8), (24, 8), (8, 24), (24, 24)] {
        let mut game = scenario(player);
        let idle = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let exact = game.object_ref(idle);
        for _ in 0..providers {
            let equipment = spawn(&mut game, player, definition, Zone::Battlefield);
            assert!(game.attach_equipment(game.object_ref(equipment), exact));
        }
        let attackers_ids: Vec<_> = (0..attackers)
            .map(|_| put(&mut game, player, "Grizzly Bears", Zone::Battlefield))
            .collect();
        game.begin_step(Step::BeginCombat);
        pass_pair(&mut game);
        for card in attackers_ids {
            act(&mut game, Action::Attack { card });
        }
        Game::take_relation_reads();
        act(&mut game, Action::FinishAttackers);
        let reads = Game::take_relation_reads();
        assert!(game.state.stack.is_empty());
        assert!(
            reads <= 4 * (providers + attackers) + 32,
            "{providers} equipment and {attackers} unrelated declarations examined {reads} relations"
        );
    }
}
