use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;

const GRACE: CardRules = CardRules {
    aura: Some(AuraSpec {
        kinds: 1,
        relation: 0,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
        TargetRule::creature_you_control(),
    ))),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RedirectPlayerAndControlledPermanentDamageToEnchantedCreatureThisTurn,
        ],
    }],
    ..CardRules::EMPTY
};

const DJERU_SHIELD: ReplacementSpec = ReplacementSpec::PreventDamageToControlledPlaneswalkers(1);
const DJERU: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DJERU_SHIELD)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DJERU_SHIELD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn walker(game: &mut Game, owner: Player, name: &str) -> CardId {
    let id = put(game, owner, name, Zone::Battlefield);
    game.state.objects[id as usize].counters.loyalty = 5;
    id
}

fn pass_pair(game: &mut Game) {
    for _ in 0..2 {
        act(game, Action::Pass);
    }
}

fn damage(game: &mut Game, hits: &[(CardId, Target, i128, bool)]) {
    let events: Vec<_> = hits
        .iter()
        .map(|&(source, target, amount, preventable)| DamageEvent {
            source: game.damage_source(source),
            target,
            amount,
            combat: false,
            preventable,
        })
        .collect();
    game.apply_damage_batch(&events);
    if game.state.replacements.is_some() {
        game.advance_replacements(false);
    }
}

#[test]
fn grace_uses_its_exact_last_creature_after_the_aura_leaves_before_resolution() {
    let grace = named("Cartouche of Knowledge");
    let _rules = fixture_rules::activate(&[(grace, &GRACE)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, grace, Zone::Hand);
    let host = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let walker = walker(&mut game, P, "Jace, Arcane Strategist");
    let source = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let destroy = put(&mut game, P, "Naturalize", Zone::Hand);

    cast(&mut game, aura, Some(Target::Card(host)));
    pass_pair(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(host))
    );
    cast(&mut game, destroy, Some(Target::Card(aura)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    settle(&mut game);

    let loyalty = game.object_view(walker).counters.loyalty;
    let hits = [
        (source, Target::Player(P), 1, false),
        (source, Target::Card(walker), 1, true),
    ];
    let mut reentered = game.clone();
    let host_before = reentered.object_ref(host);
    reentered.move_object(host, Zone::Graveyard);
    reentered.move_object(host, Zone::Battlefield);
    assert_ne!(reentered.object_ref(host), host_before);
    damage(&mut reentered, &hits);
    assert_eq!(reentered.state.players[P.index()].life, 19);
    assert_eq!(reentered.object_view(walker).counters.loyalty, loyalty - 1);
    assert_eq!(reentered.object_view(host).damage, 0);

    damage(&mut game, &hits);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.object_view(walker).counters.loyalty, loyalty);
    assert_eq!(game.object_view(host).damage, 2);
}

#[test]
fn controlled_planeswalker_prevention_applies_to_each_preventable_hit() {
    let djeru = named("Serra Angel");
    let _rules = fixture_rules::activate(&[(djeru, &DJERU)]);
    let mut game = scenario(P);
    let provider = spawn(&mut game, P, djeru, Zone::Hand);
    cast(&mut game, provider, None);
    settle(&mut game);
    let other = walker(&mut game, P, "Karn, Scion of Urza");
    let foreign = walker(&mut game, P.other(), "Jace, Wielder of Mysteries");
    let walker = walker(&mut game, P, "Jace, Arcane Strategist");
    let first = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let counters = [walker, other, foreign].map(|id| game.object_view(id).counters.loyalty);
    damage(
        &mut game,
        &[
            (first, Target::Card(walker), 1, true),
            (second, Target::Card(walker), 1, true),
            (first, Target::Card(other), 2, true),
            (second, Target::Card(other), 1, false),
            (second, Target::Card(foreign), 1, true),
            (second, Target::Player(P), 1, true),
        ],
    );
    assert_eq!(game.object_view(walker).counters.loyalty, counters[0]);
    assert_eq!(game.object_view(other).counters.loyalty, counters[1] - 2);
    assert_eq!(game.object_view(foreign).counters.loyalty, counters[2] - 1);
    assert_eq!(game.state.players[P.index()].life, 19);
}

const BLANK_CREATURES: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EnchantedPlayerCreatures,
    condition: None,
    power: Some(LiveStatValue::Fixed(1)),
    toughness: Some(LiveStatValue::Fixed(1)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const SPLENDOR: CardRules = CardRules {
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::RemoveLiveAbilities(BLANK_CREATURES),
                StaticAbilityFragment::LiveBase(0, BLANK_CREATURES),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::EnchantedPlayerNonmanaNonloyaltyActivationsProhibited,
            ],
        },
    ],
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Player {
        opponent_only: false,
    }))),
    extras: &CardExtras {
        enchant_player: true,
        live_static_effects: &[BLANK_CREATURES],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn enchanted_player_creatures_are_blanked_and_nonmana_nonloyalty_activations_stop() {
    let curse = named("Curse of the Bloody Tome");
    let _rules = fixture_rules::activate(&[(curse, &SPLENDOR)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, curse, Zone::Hand);
    let dragon = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let foreign_dragon = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
    let land = put(&mut game, P, "Island", Zone::Battlefield);
    let walker = walker(&mut game, P, "Jace, Arcane Strategist");
    let equipment = put(&mut game, P, "Bonesplitter", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).attached_to_player, Some(P));
    let activate = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate(equipment));
    assert_eq!(stats(&game, dragon), (1, 1));
    assert!(!game.object_view(dragon).keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, foreign_dragon), (5, 5));
    assert!(game.legal_actions().iter().any(
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == land)
            || matches!(action, Action::TapMana { card } if *card == land)
    ));
    act(&mut game, activate(walker));
    pay(&mut game);
    settle(&mut game);
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, dragon), (5, 5));
    act(&mut game, activate(equipment));
}

#[test]
fn grace_follows_reattachment_then_keeps_that_exact_host_on_departure() {
    let grace = named("Cartouche of Knowledge");
    let _rules = fixture_rules::activate(&[(grace, &GRACE)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, grace, Zone::Hand);
    let first = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let second = put(&mut game, P, "Shivan Dragon", Zone::Battlefield);
    let source = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(first)));
    settle(&mut game);
    game.reattach_battlefield_aura(game.object_ref(aura), game.object_ref(second));
    let hit = [(source, Target::Player(P), 1, true)];
    damage(&mut game, &hit);
    assert_eq!(game.object_view(first).damage, 0);
    assert_eq!(game.object_view(second).damage, 1);
    game.move_object(aura, Zone::Graveyard);
    damage(&mut game, &hit);
    assert_eq!(game.object_view(first).damage, 0);
    assert_eq!(game.object_view(second).damage, 2);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn other_horses_are_indestructible_even_if_they_are_not_creatures() {
    const SUNMARE: CardRules = CardRules {
        effect: Effect::Creature(5, 5),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledSubtypeUnionKeywords {
                subtypes: &["Horse"],
                creature_only: false,
                legendary: false,
                other: true,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
        }],
        ..CardRules::EMPTY
    };
    const KINDRED_AURA: CardRules = CardRules {
        aura: Some(AuraSpec {
            kinds: 1,
            relation: 0,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            },
        }),
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
            TargetRule::creature_you_control(),
        ))),
        keywords: Keywords::CHANGELING,
        ..CardRules::EMPTY
    };
    let mare = named("Shield Mare");
    let kindred = named("Lignify");
    let _rules = fixture_rules::activate(&[(mare, &SUNMARE), (kindred, &KINDRED_AURA)]);
    let mut game = scenario(P);
    let provider = spawn(&mut game, P, mare, Zone::Battlefield);
    let own = put(&mut game, P, "Diamond Mare", Zone::Battlefield);
    let opposing = put(&mut game, P.other(), "Diamond Mare", Zone::Battlefield);
    let attached = spawn(&mut game, P, kindred, Zone::Hand);
    cast(&mut game, attached, Some(Target::Card(own)));
    settle(&mut game);
    assert!(game.object_view(attached).has_subtype("Horse"));
    assert_eq!(game.object_view(attached).kinds & 1, 0);
    for (id, indestructible) in [
        (provider, false),
        (own, true),
        (opposing, false),
        (attached, true),
    ] {
        assert_eq!(
            game.object_view(id)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE),
            indestructible
        );
    }
    let naturalize = put(&mut game, P, "Naturalize", Zone::Hand);
    cast(&mut game, naturalize, Some(Target::Card(attached)));
    settle(&mut game);
    assert_eq!(game.object_view(attached).zone, Zone::Battlefield);
    game.move_object(provider, Zone::Graveyard);
    assert!(
        !game
            .object_view(attached)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    assert!(
        !game
            .object_view(own)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn splendor_tracks_new_creatures_keeps_special_actions_and_respects_later_layers() {
    let curse = named("Curse of the Bloody Tome");
    let _rules = fixture_rules::activate(&[(curse, &SPLENDOR)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, curse, Zone::Hand);
    cast(&mut game, aura, Some(Target::Player(P)));
    settle(&mut game);
    let cat = put(&mut game, P, "Sacred Cat", Zone::Graveyard);
    let form = put(&mut game, P, "Riddleform", Zone::Hand);
    let elf = put(&mut game, P, "Elvish Visionary", Zone::Hand);
    let changing = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
    let theft = put(&mut game, P, "Act of Treason", Zone::Hand);
    let land = put(&mut game, P, "Island", Zone::Hand);
    let announce = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce(cat));
    act(&mut game, Action::PlayLand { card: land });
    act(&mut game, Action::TapMana { card: land });
    cast(&mut game, form, None);
    settle(&mut game);
    reject(&mut game, announce(form));
    let draws = game.state.players[P.index()].cards_drawn_this_turn;
    cast(&mut game, elf, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, draws);
    assert_eq!(stats(&game, elf), (1, 1));

    cast(&mut game, theft, Some(Target::Card(changing)));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(stats(&game, form), (3, 3));
    assert!(game.object_view(form).keywords.contains(Keywords::FLYING));
    settle(&mut game);
    assert_eq!(game.object_view(changing).controller, P);
    assert_eq!(stats(&game, changing), (1, 1));
    assert!(
        !game
            .object_view(changing)
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn splendor_observation_shares_same_seat_creature_membership_and_base_sources() {
    let curse = named("Curse of the Bloody Tome");
    let _rules = fixture_rules::activate(&[(curse, &SPLENDOR)]);
    for (creature_count, curse_count) in [(12, 2), (48, 2), (12, 12), (48, 12)] {
        let mut game = scenario(P);
        let creatures: Vec<_> = (0..creature_count)
            .map(|_| put(&mut game, P, "Shivan Dragon", Zone::Battlefield))
            .collect();
        let foreign = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
        for _ in 0..curse_count {
            game.state.players[P.index()].mana = [8; 6];
            let aura = spawn(&mut game, P, curse, Zone::Hand);
            cast(&mut game, aura, Some(Target::Player(P)));
            settle(&mut game);
            assert_eq!(game.object_view(aura).attached_to_player, Some(P));
        }
        Game::take_enchanted_player_layer_rows();
        let observation = game.observe(P.other());
        let visits = Game::take_enchanted_player_layer_rows();
        for id in creatures {
            let view = observation
                .objects
                .iter()
                .find(|object| object.id == id)
                .unwrap();
            assert_eq!((view.power, view.toughness), (1, 1));
            assert!(!view.keywords.contains(Keywords::FLYING));
        }
        assert_eq!(stats(&game, foreign), (5, 5));
        let objects = game.state.objects.len();
        assert!(
            (objects..=2 * objects + 2 * (creature_count + curse_count)).contains(&visits),
            "{creature_count} affected creatures and {curse_count} actual Auras scanned {visits} rows for {objects} objects"
        );
    }
}

#[test]
fn splendor_dependency_work_scales_with_copies_suppressing_an_active_creature_grant() {
    let keywords = Keywords::VIGILANCE.union(Keywords::DEATHTOUCH);
    let counts = [8, 16].map(|copies| {
        let mut game = scenario(P);
        let hunter = put(&mut game, P, "Tenacious Hunter", Zone::Hand);
        let witness = put(&mut game, P.other(), "Hill Giant", Zone::Battlefield);
        let grind = put(&mut game, P, "Grind // Dust", Zone::Hand);
        cast(&mut game, hunter, None);
        settle(&mut game);
        assert!(!game.keywords(hunter).intersects(keywords));
        act(
            &mut game,
            Action::AnnounceSplit {
                card: grind,
                half: SplitHalf::Left,
                method: CastMethod::Normal,
                flash_surcharge: false,
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(witness),
            },
        );
        act(&mut game, Action::FinishTargets);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(witness, CounterKind::MinusOne), 1);
        assert!(game.keywords(hunter).contains(keywords));

        for _ in 0..copies {
            game.state.players[P.index()].mana = [8; 6];
            let splendor = put(&mut game, P, "Overwhelming Splendor", Zone::Hand);
            cast(&mut game, splendor, Some(Target::Player(P)));
            settle(&mut game);
            assert_eq!(game.object_view(splendor).attached_to_player, Some(P));
        }

        Game::take_layer_six_dependency_rows();
        let observation = game.observe(P.other());
        let rows = Game::take_layer_six_dependency_rows();
        let hunter = observation
            .objects
            .iter()
            .find(|object| object.id == hunter)
            .unwrap();
        assert_eq!((hunter.power, hunter.toughness), (1, 1));
        assert!(!hunter.keywords.intersects(keywords));
        rows
    });
    assert!(counts[0] > 0, "the observation must evaluate layer six");
    assert!(
        counts[1] <= 2 * counts[0] + 16 && counts[1] <= 128,
        "eight and sixteen Auras used {counts:?} dependency row visits"
    );
}

#[test]
fn grace_batch_reuses_the_absence_of_another_recipient_across_many_hits() {
    let grace = named("Cartouche of Knowledge");
    let _rules = fixture_rules::activate(&[(grace, &GRACE)]);
    for count in [12, 48] {
        let mut game = scenario(P);
        let aura = spawn(&mut game, P, grace, Zone::Hand);
        let host = put(&mut game, P, "Palace Guard", Zone::Battlefield);
        game.add_counter(host, CounterKind::PlusOne, count as u64);
        walker(&mut game, P.other(), "The Wanderer");
        cast(&mut game, aura, Some(Target::Card(host)));
        settle(&mut game);
        let mut hits: Vec<_> = (0..count)
            .map(|_| {
                let source = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
                (source, Target::Card(host), 1, true)
            })
            .collect();
        // This foreign hit actually needs a different replacement and forces
        // simultaneous processing without another recipient protected by Grace.
        hits.push((hits[0].0, Target::Player(P.other()), 1, true));

        Game::take_damage_redirection_suffix_rows();
        damage(&mut game, &hits);
        let rows = Game::take_damage_redirection_suffix_rows();
        assert!(game.state.replacements.is_none());
        assert_eq!(game.object_view(host).damage, count as i128);
        assert_eq!(game.state.players[P.other().index()].life, 20);
        assert!(
            (count..=4 * (count + 1)).contains(&rows),
            "{count} actual hits checked {rows} suffix rows",
        );
    }
}

#[test]
fn grace_forgets_every_zeroed_hit_when_a_whole_event_shield_is_chosen() {
    let grace = named("Cartouche of Knowledge");
    let _rules = fixture_rules::activate(&[(grace, &GRACE)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, grace, Zone::Hand);
    let host = put(&mut game, P, "Palace Guard", Zone::Battlefield);
    let decoy = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let first = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
    let second = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(host)));
    settle(&mut game);
    for id in [host, decoy] {
        game.add_counter(id, CounterKind::Shield, 1);
    }
    damage(
        &mut game,
        &[
            (first, Target::Card(decoy), 1, true),
            (second, Target::Card(decoy), 1, true),
            (first, Target::Card(host), 1, true),
        ],
    );
    act(&mut game, Action::ChooseDamageEvent { index: 1 });
    let source = game.object_ref(decoy);
    act(
        &mut game,
        Action::ChooseDamagePrevention {
            source,
            prevention: DamagePreventionKind::ShieldCounter,
        },
    );
    assert!(game.state.replacements.is_none());
    for id in [host, decoy] {
        assert_eq!(game.counter_count(id, CounterKind::Shield), 0);
        assert_eq!(game.object_view(id).damage, 0);
    }
}

#[test]
fn grace_drops_the_original_seat_witness_after_a_printed_redirect() {
    const EFFECT: ReplacementSpec = ReplacementSpec::RedirectControllerDamageToEnchantedCreature;
    const ANY_HOST: CardRules = CardRules {
        effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }))),
        aura: Some(AuraSpec {
            kinds: 1,
            relation: -1,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::NONE,
            },
        }),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, EFFECT)],
        }],
        extras: &CardExtras {
            replacement_effects: &[EFFECT],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let grace = named("Cartouche of Knowledge");
    let redirect = named("With Great Power . . .");
    let _rules = fixture_rules::activate(&[(grace, &GRACE), (redirect, &ANY_HOST)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, grace, Zone::Hand);
    let static_aura = spawn(&mut game, P, redirect, Zone::Hand);
    let host = put(&mut game, P, "Palace Guard", Zone::Battlefield);
    let foreign = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    let source = put(&mut game, P.other(), "Shivan Dragon", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(host)));
    settle(&mut game);
    cast(&mut game, static_aura, Some(Target::Card(foreign)));
    settle(&mut game);
    assert_eq!(
        game.object_view(static_aura).attached_to,
        Some(game.object_ref(foreign))
    );
    game.add_counter(host, CounterKind::Shield, 1);
    damage(
        &mut game,
        &[
            (source, Target::Player(P), 1, true),
            (source, Target::Card(host), 1, true),
        ],
    );
    let source = game.object_ref(static_aura);
    let action = Action::ChooseReplacement { source, ability: 0 };
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|row| *row == action)
        .unwrap();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    assert!(game.state.replacements.is_none());
    assert_eq!(game.counter_count(host, CounterKind::Shield), 0);
    assert_eq!(game.object_view(host).damage, 0);
    assert_eq!(game.object_view(foreign).damage, 1);
    assert_eq!(game.state.players[P.index()].life, 20);
}

#[test]
fn splendor_blanks_intrinsic_replacement_before_a_creature_enters() {
    let curse = named("Curse of the Bloody Tome");
    let _rules = fixture_rules::activate(&[(curse, &SPLENDOR)]);
    let mut game = scenario(P);
    let outside = put(&mut game, P, "Stonecoil Serpent", Zone::Hand);
    let cast_serpent = |game: &mut Game, card| {
        act(game, Action::AnnounceCast { card });
        act(game, Action::ChooseX { value: 2 });
        pay(game);
        settle(game);
    };
    cast_serpent(&mut game, outside);
    assert_eq!(game.counter_count(outside, CounterKind::PlusOne), 2);
    let aura = spawn(&mut game, P, curse, Zone::Hand);
    cast(&mut game, aura, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(stats(&game, outside), (3, 3));
    let entrant = put(&mut game, P, "Stonecoil Serpent", Zone::Hand);
    cast_serpent(&mut game, entrant);
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 0);
    assert_eq!(stats(&game, entrant), (1, 1));
}

#[test]
fn splendor_reuses_ordinary_creature_suppression_during_a_mass_return() {
    let curse = named("Curse of the Bloody Tome");
    let _rules = fixture_rules::activate(&[(curse, &SPLENDOR)]);
    for (copies, external_tap) in [(8, false), (32, false), (8, true)] {
        let mut game = scenario(P);
        let aura = spawn(&mut game, P, curse, Zone::Hand);
        cast(&mut game, aura, Some(Target::Player(P)));
        settle(&mut game);
        assert_eq!(game.object_view(aura).attached_to_player, Some(P));
        if external_tap {
            put(
                &mut game,
                P.other(),
                "Authority of the Consuls",
                Zone::Battlefield,
            );
        }
        let ghouls: Vec<_> = (0..copies)
            .map(|_| put(&mut game, P, "Diregraf Ghoul", Zone::Graveyard))
            .collect();
        let bidding = put(&mut game, P, "Bloodline Bidding", Zone::Hand);
        cast(&mut game, bidding, None);
        pass_pair(&mut game);
        assert!(game.observe(P).creature_type_choice.is_some());
        Game::take_relation_reads();
        act(
            &mut game,
            Action::ChooseCreatureType {
                creature_type: CreatureType::from_name("Zombie").unwrap(),
            },
        );
        let rows = Game::take_relation_reads();
        if external_tap {
            assert_eq!(
                game.state.pending,
                Pending::OrderTriggers { player: P.other() }
            );
        }
        for id in ghouls {
            let entrant = game.object_view(id);
            assert_eq!(entrant.zone, Zone::Battlefield);
            assert_eq!(entrant.tapped, external_tap);
            assert_eq!((entrant.power, entrant.toughness), (1, 1));
        }
        if !external_tap {
            assert!(
                rows <= copies * 3,
                "{copies} simultaneous entries used {rows} relation reads"
            );
        }
    }
}

#[test]
fn splendor_mass_return_avoids_full_entry_previews_under_opposing_mycosynth() {
    let widths = [8, 32];
    let previews = widths.map(|copies| {
        let opponent = P.other();
        let mut game = scenario(opponent);
        let mycosynth = put(&mut game, opponent, "Encroaching Mycosynth", Zone::Hand);
        let foreign = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        cast(&mut game, mycosynth, None);
        settle(&mut game);
        assert_ne!(game.object_view(foreign).kinds & 16, 0);
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
        game.begin_step(Step::Main1);
        game.give_priority();

        game.state.players[P.index()].mana = [8; 6];
        let curse = put(&mut game, P, "Overwhelming Splendor", Zone::Hand);
        cast(&mut game, curse, Some(Target::Player(P)));
        settle(&mut game);
        assert_eq!(game.object_view(curse).attached_to_player, Some(P));

        let ghouls: Vec<_> = (0..copies)
            .map(|_| put(&mut game, P, "Diregraf Ghoul", Zone::Graveyard))
            .collect();
        let bidding = put(&mut game, P, "Bloodline Bidding", Zone::Hand);
        cast(&mut game, bidding, None);
        pass_pair(&mut game);
        Game::take_enchanted_player_entry_previews();
        act(
            &mut game,
            Action::ChooseCreatureType {
                creature_type: CreatureType::from_name("Zombie").unwrap(),
            },
        );
        let checked = Game::take_enchanted_player_entry_previews();
        for id in ghouls {
            let entrant = game.object_view(id);
            assert_eq!(entrant.zone, Zone::Battlefield);
            assert_eq!(entrant.kinds & (1 | 16), 1);
            assert!(!entrant.tapped);
            assert_eq!((entrant.power, entrant.toughness), (1, 1));
        }
        checked
    });
    assert_eq!(
        previews,
        [0, 0],
        "full creature-entry previews at widths {widths:?}"
    );
}

#[test]
fn splendor_suppresses_raw_fixed_counters_and_native_entry_copy_choices() {
    let curse = named("Curse of the Bloody Tome");
    let _rules = fixture_rules::activate(&[(curse, &SPLENDOR)]);
    let mut game = scenario(P);
    let aura = spawn(&mut game, P, curse, Zone::Hand);
    let donor = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let native = put(&mut game, P, "Mirror Image", Zone::Hand);
    let javelineer = put(&mut game, P, "Icatian Javelineers", Zone::Hand);
    cast(&mut game, aura, Some(Target::Player(P)));
    settle(&mut game);

    cast(&mut game, javelineer, None);
    settle(&mut game);
    assert_eq!(game.object_view(javelineer).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(javelineer, CounterKind::Javelin), 0);

    cast(&mut game, native, None);
    settle(&mut game);
    assert_eq!(game.object_view(native).card, named("Mirror Image"));
    assert_eq!(stats(&game, native), (1, 1));
    assert_eq!(stats(&game, donor), (1, 1));
}
