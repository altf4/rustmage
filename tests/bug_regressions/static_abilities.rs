use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GNOME: Card = Card::from_catalogue_id(5267);

#[test]
fn only_an_unchanged_first_pass_reuses_the_settled_board() {
    let p = Player::P0;
    let mut game = scenario(p);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    put(&mut game, p, "Short Sword", Zone::Battlefield);
    let card = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card });
    let settled = game.snapshot();
    let mut indexed = game.clone();
    let mut damaged = game.clone();
    let mut losing = game.clone();

    Game::take_control_attachment_visits();
    act(&mut game, Action::Pass);
    assert_eq!(Game::take_control_attachment_visits(), 0);
    assert_eq!(game.actor(), Some(p.other()));
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&settled).unwrap();
    Game::take_control_attachment_visits();
    act(&mut indexed, Action::Pass);
    assert!(Game::take_control_attachment_visits() > 0);
    assert_eq!(indexed.snapshot(), game.snapshot());
    act(&mut game, Action::Pass);
    assert_ne!(game.state.step, Step::Main1);

    damaged.state.objects[bear as usize].damage = 2;
    act(&mut damaged, Action::Pass);
    assert_eq!(damaged.state.objects[bear as usize].zone, Zone::Graveyard);
    losing.state.players[0].life = 0;
    act(&mut losing, Action::Pass);
    assert_eq!(losing.state.outcome, Some(Outcome::Winner(p.other())));
}

fn army(name: &str, size: usize) -> (Game, Vec<CardId>) {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, name, Zone::Battlefield);
    if name == "Curse of Hospitality" {
        game.state.objects[source as usize].attached_to_player = Some(p.other());
    }
    let mut attackers = Vec::new();
    for _ in 0..size {
        let card = spawn(&mut game, p, GNOME, Zone::Battlefield);
        game.state.objects[card as usize].tapped = true;
        game.state.attackers.push(Attacker {
            card,
            defender: Some(CombatDefender::Player(p.other())),
            blocked: false,
        });
        attackers.push(card);
    }
    game.state.step = Step::Blockers;
    (game, attackers)
}

#[test]
fn attached_combat_restrictions_forbid_attack_and_block_until_the_aura_leaves() {
    let p = Player::P0;
    for name in ["Pacifism", "Planar Disruption", "Desert's Hold"] {
        let mut game = scenario(p);
        let card = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let first = put(&mut game, p, name, Zone::Hand);
        let second = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, first, Some(Target::Card(card)));
        settle(&mut game);
        cast(&mut game, second, Some(Target::Card(blocker)));
        settle(&mut game);

        game.state.step = Step::Attackers;
        game.state.pending = Pending::Attackers;
        let attack = Action::Attack { card };
        assert!(!game.legal_actions().contains(&attack), "{name}");
        reject(&mut game, attack.clone());
        game.move_object(first, Zone::Graveyard);
        act(&mut game, attack);
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);

        let block = Action::Block {
            blocker,
            attacker: card,
        };
        assert!(!game.legal_actions().contains(&block), "{name}");
        reject(&mut game, block.clone());
        game.move_object(second, Zone::Graveyard);
        act(&mut game, block);
    }
}

#[test]
fn each_attachment_has_only_one_recipient_for_abilities_and_rules() {
    let player = Player::P0;
    for size in [40, 256] {
        let mut game = scenario(player);
        let mut bearers = Vec::new();
        for _ in 0..size {
            let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
            let equipment = put(&mut game, player, "Rope", Zone::Battlefield);
            game.state.objects[equipment as usize].attached_to = Some(game.object_ref(bearer));
            bearers.push(bearer);
        }

        Game::limit_next_legality_check(200 * game.state.objects.len());
        let evaluation = game
            .check_work(|| ability_evaluation::evaluate_abilities(&game))
            .unwrap_or_else(|| panic!("scanned the board for each of {size} attachments"));
        for bearer in bearers {
            assert_eq!(
                evaluation.result.objects[bearer as usize].keywords,
                Keywords::REACH.union(Keywords::MAX_ONE_BLOCKER)
            );
        }
    }
}

#[test]
fn ability_work_scales_with_the_army() {
    for (name, expected) in [
        ("Garruk's Uprising", Keywords::TRAMPLE),
        ("Aggressive Mammoth", Keywords::TRAMPLE),
        ("Khenra Charioteer", Keywords::TRAMPLE),
        ("Nylea's Forerunner", Keywords::TRAMPLE),
        ("Kaheera, the Orphanguard", Keywords::NONE),
        ("Blade Historian", Keywords::DOUBLE_STRIKE),
        ("Hellspur Posse Boss", Keywords::NONE),
        ("At Knifepoint", Keywords::NONE),
        ("Toby, Beastie Befriender", Keywords::FLYING),
        (
            "Jetmir, Nexus of Revels",
            Keywords::VIGILANCE
                .union(Keywords::TRAMPLE)
                .union(Keywords::DOUBLE_STRIKE),
        ),
        ("Oviya, Automech Artisan", Keywords::TRAMPLE),
        ("Curse of Hospitality", Keywords::TRAMPLE),
        ("Yuan-Ti Malison", Keywords::NONE),
        ("Gutter Skulker", Keywords::NONE),
    ] {
        for n in [40, 171] {
            let (game, attackers) = army(name, n);
            // A grant may pass over the board, but must not count the same
            // objects or walk the attacker list again for each recipient.
            Game::limit_next_legality_check(200 * game.state.objects.len());
            let evaluation = game
                .check_work(|| ability_evaluation::evaluate_abilities(&game))
                .unwrap_or_else(|| panic!("{name} exceeded the ability budget at {n}"));
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                let query = game.characteristic_query();
                for &id in &attackers {
                    assert_eq!(query.keywords(id), expected, "{name}");
                }
            })
            .unwrap_or_else(|| panic!("{name} exceeded the keyword budget at {n}"));
            for id in attackers {
                assert_eq!(
                    evaluation.result.objects[id as usize].keywords, expected,
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn stat_work_scales_with_the_army() {
    for (name, expected) in [
        ("Glorious Anthem", (2, 2)),
        ("Goblin Oriflamme", (2, 1)),
        ("Ferocity of the Wilds", (2, 1)),
        ("Spider-Ham, Peter Porker", (1, 1)),
        ("Jetmir, Nexus of Revels", (4, 1)),
        ("Cid, Timeless Artificer", (2, 2)),
    ] {
        for n in [40, 171] {
            let (game, attackers) = army(name, n);
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                let query = game.characteristic_query();
                for id in attackers {
                    let stats = query.stats(id);
                    assert_eq!((stats.power, stats.toughness), expected, "{name}");
                }
            })
            .unwrap_or_else(|| panic!("{name} exceeded the stat budget at {n}"));
        }
    }
}

#[test]
fn layer_storage_is_reused_only_after_the_last_reader_leaves() {
    let (game, ids) = army("Doubling Season", 16);
    let mut other = game.clone();
    let id = ids[0];
    other.grant_keyword_effects(&[id], other.object_ref(id), Keywords::TRAMPLE);
    let old = ability_evaluation::evaluate_abilities(&game);
    let reader = old.clone();
    drop(old);
    let current = ability_evaluation::evaluate_abilities(&other);
    let storage = current.result.objects.as_ptr();
    assert_ne!(reader.result.objects.as_ptr(), storage);
    assert!(
        current.result.objects[id as usize]
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    assert!(
        !reader.result.objects[id as usize]
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    drop(current);
    let fresh = ability_evaluation::evaluate_abilities(&game);
    assert_eq!(fresh.result.objects.as_ptr(), storage);
    assert!(
        !fresh.result.objects[id as usize]
            .keywords
            .contains(Keywords::TRAMPLE)
    );
}

#[test]
fn local_sba_candidates_keep_damage_and_counters_separate_on_identical_tokens() {
    let (mut game, tokens) = army("Doubling Season", 40);
    game.state.objects[tokens[1] as usize].damage = 1;
    game.state.objects[tokens[2] as usize].deathtouch_since_sba = true;
    game.state.objects[tokens[3] as usize].growth.toughness = -1;
    game.state.objects[tokens[4] as usize].counters.minus_one = 1;
    let paired = tokens[5];
    game.state.objects[paired as usize].counters.plus_one = 1;
    game.state.objects[paired as usize].counters.minus_one = 1;

    // A single replacement provider makes full stat queries observable.
    Game::take_layered_stat_work();
    let batch = game.collect_sba_batch();
    let (visits, _) = Game::take_layered_stat_work();
    assert_eq!(
        batch,
        Game::with_full_sba_checks(|| game.collect_sba_batch())
    );
    assert_eq!(batch.destruction_deaths.as_slice(), &tokens[1..3]);
    assert_eq!(batch.deaths.as_slice(), &tokens[3..5]);
    assert_eq!(batch.pairs.as_slice(), &[(game.object_ref(paired), 1)]);
    assert!(
        visits <= 5,
        "{visits} stat provider visits for five candidates"
    );
    game.state_based_actions();
    for &id in &tokens[1..5] {
        assert_eq!(game.state.objects[id as usize].zone, Zone::Outside);
    }
    assert_eq!(game.state.objects[paired as usize].zone, Zone::Battlefield);
    assert_eq!(game.counter_count(paired, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(paired, CounterKind::MinusOne), 0);
}

#[test]
fn a_dying_lord_exposes_undamaged_tokens_in_the_next_sba_batch() {
    let (mut game, tokens) = army("Doubling Season", 8);
    game.state_based_actions();
    let before = game.snapshot();
    let lord = put(&mut game, Player::P0, "Benalish Marshal", Zone::Battlefield);
    put(
        &mut game,
        Player::P1,
        "Kaervek, the Spiteful",
        Zone::Battlefield,
    );
    game.state.objects[lord as usize].damage = 2;

    let batch = game.collect_sba_batch();
    assert!(batch.deaths.is_empty());
    assert_eq!(batch.destruction_deaths.as_slice(), &[lord]);
    game.state_based_actions();
    assert_eq!(game.state.objects[lord as usize].zone, Zone::Graveyard);
    for &id in &tokens {
        assert_eq!(game.state.objects[id as usize].zone, Zone::Outside);
    }
    game.restore(&before).unwrap();
    game.state_based_actions();
    assert_eq!(game.snapshot(), before);
}

#[test]
fn colorless_lords_scale_over_large_armies_and_follow_effective_colors() {
    const POWER: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        extras: &CardExtras {
            devoid: true,
            ..CardExtras::EMPTY
        },
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::OtherControlledColorlessCreatureBonus(Stats {
                    power: 1,
                    toughness: 0,
                }),
            ],
        }],
        ..CardRules::EMPTY
    };
    const TOUGHNESS: CardRules = CardRules {
        effect: Effect::Creature(0, 5),
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[
                StaticAbilityFragment::OtherControlledColorlessCreatureBonus(Stats {
                    power: 0,
                    toughness: 1,
                }),
            ],
        }],
        ..POWER
    };
    const COLORLESS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(0),
                duration: AnimationDuration::EndOfTurn,
            }],
        ),
        ..CardRules::EMPTY
    };
    let power = Card::from_name("Hill Giant").unwrap();
    let toughness = Card::from_name("Aegis Turtle").unwrap();
    let opt = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(power, &POWER), (toughness, &TOUGHNESS), (opt, &COLORLESS)]);
    let player = Player::P0;
    for size in [40, 171] {
        let (mut game, recipients) = army("Bear Cub", size);
        let power = spawn(&mut game, player, power, Zone::Battlefield);
        let toughness = spawn(&mut game, player, toughness, Zone::Battlefield);
        let enemy = spawn(&mut game, player.other(), GNOME, Zone::Battlefield);
        let colored = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let attackers = game.state.attackers.clone();
        for attacking in [false, true] {
            game.state.attackers = if attacking {
                attackers.clone()
            } else {
                Default::default()
            };
            // Observe the same public battlefield without pricing the priority holder's menu.
            Game::limit_next_legality_check(120 * game.state.objects.len());
            let observed = game
                .check_work(|| game.observe(player.other()))
                .unwrap_or_else(|| panic!("public observation exceeded the budget at {size}"));
            assert!(observed.actions.is_empty());
            let mut rows = observed.objects.iter();
            for &recipient in &recipients {
                let row = rows.by_ref().find(|row| row.id == recipient).unwrap();
                assert_eq!((row.power, row.toughness, row.attacking), (2, 2, attacking));
            }

            Game::take_layered_stat_work();
            Game::limit_next_legality_check(80 * game.state.objects.len());
            game.check_work(|| {
                let query = game.characteristic_query();
                for &recipient in &recipients {
                    assert_eq!(
                        query.stats(recipient),
                        Stats {
                            power: 2,
                            toughness: 2
                        }
                    );
                }
            })
            .expect("separate stat reads must not rescan the colorless army");
            let (providers, counts) = Game::take_layered_stat_work();
            assert!(providers <= 3 * size);
            assert_eq!(counts, 0);
        }
        assert_eq!(stats(&game, power), (3, 3));
        assert_eq!(stats(&game, toughness), (1, 5));
        assert_eq!(stats(&game, enemy), (1, 1));
        assert_eq!(stats(&game, colored), (2, 2));

        game.state.step = Step::Main1;
        game.state.attackers.clear();
        let shifted = spawn(&mut game, player, opt, Zone::Hand);
        let colored_spell = put(&mut game, player, "Cerulean Wisps", Zone::Hand);
        cast(&mut game, shifted, Some(Target::Card(colored)));
        settle(&mut game);
        assert_eq!(stats(&game, colored), (3, 3));
        cast(&mut game, colored_spell, Some(Target::Card(recipients[0])));
        settle(&mut game);
        assert_eq!(stats(&game, recipients[0]), (1, 1));
        game.change_controller(game.object_ref(power), player.other());
        assert_eq!(stats(&game, enemy), (2, 1));
        assert_eq!(stats(&game, recipients[1]), (1, 2));
    }
}

#[test]
fn other_creature_bonuses_track_new_recipients_and_ability_loss_across_sets() {
    let p = Player::P1;
    for (name, body) in [
        ("Bard's Company", (2, 3)),
        ("Captain Jean-Luc Picard", (2, 3)),
        ("Maja, Bretagard Protector", (2, 3)),
        ("Benalish Marshal", (3, 3)),
        ("Trostani Discordant", (1, 4)),
    ] {
        let mut game = scenario(p);
        let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let provider = put(&mut game, p, name, Zone::Battlefield);
        let token = spawn(&mut game, p, GNOME, Zone::Battlefield);
        let opponent = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let check = |game: &Game, increase: i128| {
            assert_eq!(stats(game, ally), (2 + increase, 2 + increase), "{name}");
            assert_eq!(stats(game, token), (1 + increase, 1 + increase), "{name}");
            assert_eq!(stats(game, opponent), (2, 2), "{name}");
        };
        assert_eq!(stats(&game, provider), body, "{name}");
        check(&game, 1);
        let aura = put(&mut game, p, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(provider)));
        settle(&mut game);
        check(&game, 0);
        game.move_object(aura, Zone::Graveyard);
        check(&game, 1);
        game.move_object(provider, Zone::Exile);
        check(&game, 0);
    }
}

#[test]
fn counter_grants_follow_ability_timestamps_but_direct_block_limits_remain() {
    let p = Player::P0;
    for (name, keyword, direct_rule, any_kind) in [
        ("Gnarlid Colony", Keywords::TRAMPLE, false, false),
        ("Trollbred Guardian", Keywords::TRAMPLE, false, false),
        ("Zegana, Utopian Speaker", Keywords::TRAMPLE, false, false),
        ("Dominion Supervisor", Keywords::TRAMPLE, false, true),
        ("Great Ugly-Looking Goblin", Keywords::MENACE, false, false),
        ("Hagra Constrictor", Keywords::MENACE, false, false),
        (
            "Michelangelo, Mutant BFF",
            Keywords::MAX_ONE_BLOCKER,
            true,
            true,
        ),
    ] {
        let mut game = scenario(p);
        let provider = put(&mut game, p, name, Zone::Battlefield);
        let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
        let plus_one = Counters::of(CounterKind::PlusOne, 1);
        game.set_counters(provider, plus_one.clone());
        game.set_counters(enemy, plus_one.clone());
        game.set_counters(creature, Counters::of(CounterKind::Stun, 1));
        assert_eq!(
            game.keywords(creature).contains(keyword),
            any_kind,
            "{name}"
        );
        assert!(!game.keywords(enemy).contains(keyword), "{name}");
        game.set_counters(creature, plus_one);
        assert!(game.keywords(creature).contains(keyword), "{name}");
        let aura = put(&mut game, p, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(
            game.keywords(creature).contains(keyword),
            direct_rule,
            "{name}"
        );
        game.move_object(aura, Zone::Graveyard);
        assert!(game.keywords(creature).contains(keyword), "{name}");
        game.move_object(provider, Zone::Exile);
        assert!(!game.keywords(creature).contains(keyword), "{name}");
    }
}

#[test]
fn jetmir_counts_are_per_source_and_refresh_when_a_creature_leaves() {
    let p = Player::P0;
    let mut game = scenario(p);
    for player in [p, p.other()] {
        put(
            &mut game,
            player,
            "Jetmir, Nexus of Revels",
            Zone::Battlefield,
        );
    }
    let ours = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let third = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let check = |game: &Game, enabled: bool| {
        let query = game.characteristic_query();
        let evaluation = ability_evaluation::evaluate_abilities(game);
        for (id, buffed) in [(ours, enabled), (theirs, false)] {
            let keywords = evaluation.result.objects[id as usize].keywords;
            assert_eq!(keywords.contains(Keywords::VIGILANCE), buffed);
            assert_eq!(query.stats(id).power, if buffed { 3 } else { 2 });
        }
    };
    check(&game, true);
    game.move_object(third, Zone::Exile);
    check(&game, false);
}

#[test]
fn subtype_unions_match_each_recipient_once_and_exclude_the_source() {
    let p = Player::P0;
    let mut game = scenario(p);
    let boss = put(&mut game, p, "Hellspur Posse Boss", Zone::Battlefield);
    let ham = put(&mut game, p, "Spider-Ham, Peter Porker", Zone::Battlefield);
    let all = put(&mut game, p, "Feisty Spikeling", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let pirate = put(&mut game, p, "Spyglass Siren", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Feisty Spikeling", Zone::Battlefield);
    let query = game.characteristic_query();
    let evaluation = ability_evaluation::evaluate_abilities(&game);
    for (id, haste, body) in [
        (boss, false, (3, 5)), // A Lizard gets the bonus, but the Boss cannot grant itself haste.
        (ham, false, (2, 2)),
        (all, true, (3, 2)),
        (bear, false, (3, 3)),
        (pirate, true, (1, 1)),
        (enemy, false, (2, 1)),
    ] {
        let keywords = evaluation.result.objects[id as usize].keywords;
        assert_eq!(keywords.contains(Keywords::HASTE), haste, "card {id}");
        let stats = query.stats(id);
        assert_eq!((stats.power, stats.toughness), body, "card {id}");
    }
}

#[test]
fn entry_modes_and_attack_status_are_independent_for_each_recipient() {
    let p = Player::P0;
    let mut game = scenario(p);
    for (player, mode) in [(p, 1), (p.other(), 0)] {
        let siege = put(&mut game, player, "Frostcliff Siege", Zone::Battlefield);
        game.set_entry_value(game.object_ref(siege), EntryChoiceValue::NamedMode(mode));
    }
    put(&mut game, p, "Blade Historian", Zone::Battlefield);
    let card = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let idle = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card });
    act(&mut game, Action::FinishAttackers);
    let query = game.characteristic_query();
    let evaluation = ability_evaluation::evaluate_abilities(&game);
    let temur = Keywords::HASTE.union(Keywords::TRAMPLE);
    for (id, power, keywords) in [
        (card, 3, temur.union(Keywords::DOUBLE_STRIKE)),
        (idle, 3, temur),
        (enemy, 2, Keywords::NONE),
    ] {
        assert_eq!(query.stats(id).power, power);
        assert_eq!(evaluation.result.objects[id as usize].keywords, keywords);
    }
}

#[test]
fn defenders_are_indexed_only_for_the_current_combat() {
    let (mut game, gnomes) = army("Curse of Hospitality", 2);
    let trample = |game: &Game| {
        let evaluation = ability_evaluation::evaluate_abilities(game);
        gnomes
            .iter()
            .map(|&id| {
                evaluation.result.objects[id as usize]
                    .keywords
                    .contains(Keywords::TRAMPLE)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(trample(&game), [true, true]);
    game.state.attackers.clear();
    assert_eq!(trample(&game), [false, false]);
    game.state.attackers.push(Attacker {
        card: gnomes[1],
        defender: Some(CombatDefender::Player(Player::P1)),
        blocked: false,
    });
    assert_eq!(trample(&game), [false, true]);
}

#[test]
fn recipient_scaling_keeps_each_creatures_own_color_count() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Forsaken Monument", Zone::Battlefield);
    let gnome = spawn(&mut game, p, GNOME, Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let query = game.characteristic_query();
    for (id, expected) in [(gnome, (3, 3)), (bear, (2, 2))] {
        let stats = query.stats(id);
        assert_eq!((stats.power, stats.toughness), expected);
    }
}

#[test]
fn boarded_window_distinguishes_player_and_battle_in_one_army() {
    let p = Player::P0;
    for n in [40, 171] {
        let (mut game, attackers) = army("Bear Cub", n);
        put(&mut game, p.other(), "Boarded Window", Zone::Battlefield);
        let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
        let defender = game.object_ref(battle);
        game.add_counter(battle, CounterKind::Defense, 8);
        game.set_battle_protector(defender, p.other());
        game.state.attackers[n - 1].defender = Some(CombatDefender::Battle(defender));
        Game::limit_next_legality_check(200 * game.state.objects.len());
        game.check_work(|| {
            let query = game.characteristic_query();
            for (index, id) in attackers.into_iter().enumerate() {
                let stats = query.stats(id);
                let power = i128::from(index == n - 1);
                assert_eq!((stats.power, stats.toughness), (power, 1));
            }
        })
        .expect("a defender lookup must not rescan the army");
    }
}

#[test]
fn mass_grants_keep_each_instance_but_order_whole_cohorts() {
    for n in [8, 64] {
        let p = Player::P0;
        let mut game = scenario(p);
        let mut ids: Vec<_> = (0..n)
            .map(|_| put(&mut game, p, "Grizzly Bears", Zone::Battlefield))
            .collect();
        let source = game.object_ref(ids[0]);
        game.grant_keyword_effects(&ids, source, Keywords::DECAYED);
        ids.push(ids[0]);
        game.grant_keyword_effects(&ids, source, Keywords::DECAYED);
        Game::take_layer_six_dependency_rows();
        let layers = ability_evaluation::evaluate_abilities(&game);
        let visits = Game::take_layer_six_dependency_rows();
        for (i, &id) in ids[..n].iter().enumerate() {
            assert_eq!(
                layers.result.objects[id as usize].decayed_instances,
                2 + usize::from(i == 0)
            );
        }
        assert_eq!(
            game.state.roles.as_ref().unwrap().keyword_effects.len(),
            2 * n + 1
        );
        assert_eq!(visits, 4, "two passes over two team grants");
    }
}

#[test]
fn mass_grants_share_post_entry_layers_for_simultaneous_tokens() {
    let measure = |n: usize| {
        let p = Player::P0;
        let mut game = scenario(p);
        let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.grant_keyword_effects(&[bear], game.object_ref(bear), Keywords::TRAMPLE);
        let before = ability_evaluation::EVALUATION_COUNT.get();
        let tokens = game.create_token_batch_capture(p, GNOME, n as u128, false, None, true);
        let evaluations = ability_evaluation::EVALUATION_COUNT.get() - before;
        assert_eq!(tokens.len(), n);
        assert!(game.keywords(bear).contains(Keywords::TRAMPLE));
        for token in tokens {
            assert!(!game.keywords(token.card).contains(Keywords::TRAMPLE));
        }
        evaluations
    };
    let (small, large) = (measure(8), measure(40));
    // The pre-entry object changes on each allocation. After entry, the
    // whole batch observes the same board regardless of the token count.
    assert!(large <= small + 32, "{small} / {large} layer evaluations");
}

#[test]
fn a_graveyard_copy_observes_entries_until_it_ceases() {
    let actor = Player::P0;
    let mut game = scenario(actor);
    let copy = game.allocate_card_copy_in_zone(
        Card::from_name("Ovalchase Daredevil").unwrap(),
        actor,
        Zone::Graveyard,
    );
    game.create_token_batch_capture(actor, GNOME, 1, false, None, true);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.cease_card_copy(copy);
    assert_eq!(game.state.entry_observers, Default::default());
    game.create_token_batch_capture(actor, GNOME, 1, false, None, true);
    assert_eq!(game.state.pending_triggers.len(), 1);
}

#[test]
fn an_observer_refreshed_while_phased_out_only_watches_after_phasing_in() {
    let actor = Player::P0;
    let mut game = scenario(actor);
    let observer = put(&mut game, actor, "Impassioned Orator", Zone::Battlefield);
    game.apply_temporary_copy(
        game.object_ref(observer),
        CopyRecipe::new(Card::GrizzlyBears),
        CopyDeadline::EndOfTurn,
    );
    game.phase_out_batch(&[observer]);
    game.expire_temporary_copies(true);
    game.create_token_batch_capture(actor, GNOME, 1, false, None, true);
    assert!(game.state.pending_triggers.is_empty());
    game.phase_in_for_untap(actor);
    game.create_token_batch_capture(actor, GNOME, 1, false, None, true);
    assert_eq!(game.state.pending_triggers.len(), 1);
}

#[test]
fn paying_with_an_entry_observer_only_removes_it_from_the_projected_index() {
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let actor = Player::P0;
    let mut game = scenario(actor);
    let observer = put(&mut game, actor, "Impassioned Orator", Zone::Battlefield);
    let goal = FundingGoal {
        actor,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let projected = FundingState::from_game(&game, &goal);
    assert!(projected.cost_departures(
        &[game.object_ref(observer)],
        Zone::Graveyard,
        &mut |next| {
            let mut after = next.projected_event_game();
            assert_eq!(after.state.entry_observers, Default::default());
            after.create_token_batch_capture(actor, GNOME, 1, false, None, true);
            assert!(after.state.pending_triggers.is_empty());
            true
        }
    ));
    game.create_token_batch_capture(actor, GNOME, 1, false, None, true);
    assert_eq!(game.state.pending_triggers.len(), 1);
}

#[test]
fn entry_observers_preserve_order_without_evaluating_unrelated_triggers() {
    let measure = |bystander| {
        let p = Player::P0;
        let mut game = scenario(p);
        let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.grant_keyword_effects(&[bear], game.object_ref(bear), Keywords::TRAMPLE);
        for _ in 0..32 {
            put(&mut game, p, bystander, Zone::Battlefield);
        }
        // A single arrival with no relevant witnesses needs no source views.
        let before = ability_evaluation::EVALUATION_COUNT.get();
        game.create_token_batch_capture(p, GNOME, 1, false, None, true);
        let single = ability_evaluation::EVALUATION_COUNT.get() - before;
        assert!(game.state.pending_triggers.is_empty());

        let orator = put(&mut game, p, "Impassioned Orator", Zone::Battlefield);
        let elf = put(&mut game, p, "Elvish Visionary", Zone::Hand);
        let warden = put(&mut game, p, "Soul Warden", Zone::Hand);
        // Event order differs from source order. The Warden sees the Elf
        // arrive with it and must trigger only once for that event.
        let events = game.move_objects_raw(&[warden, elf], Zone::Battlefield);
        let before = ability_evaluation::EVALUATION_COUNT.get();
        game.finish_zone_events(&events, &[]);
        let evaluations = ability_evaluation::EVALUATION_COUNT.get() - before;
        let sources: Vec<_> = game
            .state
            .pending_triggers
            .iter()
            .map(|packet| packet.source.unwrap().id)
            .collect();
        assert_eq!(sources, [orator, orator, elf, warden]);
        let registered = game.snapshot();
        let mut branch = game.clone();
        branch.move_object(warden, Zone::Graveyard);
        branch.move_object(orator, Zone::Graveyard);
        assert_eq!(branch.state.entry_observers, Default::default());
        assert_ne!(game.state.entry_observers, branch.state.entry_observers);
        branch.restore(&registered).unwrap();
        assert_eq!(branch.snapshot(), game.snapshot());
        (single, evaluations)
    };
    let quiet = measure("Grizzly Bears");
    assert_eq!(measure("Elvish Visionary"), quiet);
    assert_eq!(measure("Guttersnipe"), quiet);
}

#[test]
fn mass_grants_share_artifact_counts_only_within_one_world_and_controller() {
    use rustmage_core::engine::characteristic_query::CharacteristicQuery;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};
    let p = Player::P0;
    let mut game = scenario(p);
    let raiders: Vec<_> = (0..16)
        .map(|_| put(&mut game, p, "Goblin Tomb Raider", Zone::Battlefield))
        .collect();
    let opposing = put(
        &mut game,
        p.other(),
        "Goblin Tomb Raider",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, p, "Ornithopter", Zone::Battlefield);
    Game::take_controlled_artifact_count_rows();
    let query = game.characteristic_query();
    for &id in &raiders {
        assert!(query.keywords(id).contains(Keywords::HASTE));
    }
    assert!(!query.keywords(opposing).contains(Keywords::HASTE));
    assert_eq!(
        Game::take_controlled_artifact_count_rows(),
        2 * game.state.objects.len()
    );
    let goal = FundingGoal {
        actor: p,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let projected = FundingState::from_game(&game, &goal);
    assert!(projected.cost_departures(
        &[game.object_ref(artifact)],
        Zone::Graveyard,
        &mut |next| {
            let absent = CharacteristicQuery::in_world(next);
            assert!(!absent.keywords(raiders[0]).contains(Keywords::HASTE));
            assert_eq!(absent.stats(raiders[0]).power, 1);
            true
        }
    ));
    assert!(query.keywords(raiders[0]).contains(Keywords::HASTE));
    assert_eq!(query.stats(raiders[0]).power, 2);

    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &id in &raiders {
        game.state.objects[id as usize].summoning_sick = true;
    }
    Game::take_controlled_artifact_count_rows();
    let menu = game.legal_actions();
    for card in raiders {
        assert!(menu.contains(&Action::Attack { card }));
    }
    assert_eq!(
        Game::take_controlled_artifact_count_rows(),
        game.state.objects.len()
    );
}

#[test]
fn self_grants_visit_only_their_provider_as_both_groups_grow() {
    for (providers, recipients) in [(1, 171), (40, 40), (171, 40), (171, 171)] {
        let p = Player::P0;
        let (mut game, tokens) = army("Bear Cub", recipients);
        let sources: Vec<_> = (0..providers)
            .map(|_| put(&mut game, p, "Tonberry", Zone::Battlefield))
            .collect();
        Game::limit_next_legality_check(200 * game.state.objects.len());
        let evaluation = game
            .check_work(|| ability_evaluation::evaluate_abilities(&game))
            .unwrap_or_else(|| panic!("self grants exceeded the budget at {providers} providers and {recipients} recipients"));
        for id in sources {
            assert_eq!(
                evaluation.result.objects[id as usize].keywords,
                Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH)
            );
        }
        for id in tokens {
            assert_eq!(
                evaluation.result.objects[id as usize].keywords,
                Keywords::NONE
            );
        }
    }
}

#[test]
fn one_attacker_does_not_require_a_board_sized_table_for_each_idle_creature() {
    let (mut game, tokens) = army("Blade Historian", 171);
    game.state.attackers.truncate(1);
    Game::limit_next_legality_check(160 * game.state.objects.len());
    game.check_work(|| {
        for (i, id) in tokens.into_iter().enumerate() {
            assert_eq!(game.keywords(id).contains(Keywords::DOUBLE_STRIKE), i == 0);
        }
    })
    .expect("each standalone lookup should only index one attacker");
}

const OTHER_FLYERS: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::OtherControlledCreatureKeywordGrant {
            keyword: Keywords::FLYING,
            grant: Keywords::INDESTRUCTIBLE,
        }],
    }],
    ..CardRules::EMPTY
};

const GRANT_FLIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
            0,
            TargetRelation::Any,
        ))),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_live_keyword_grant_can_exclude_its_provider_on_a_large_board() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &OTHER_FLYERS),
        (Card::from_name("Opt").unwrap(), &GRANT_FLIGHT),
    ]);
    let player = Player::P0;
    for size in [40, 171] {
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let mut recipients = Vec::new();
        for index in 0..size {
            let printed_flying = index > 0 && index % 2 == 0;
            let id = if printed_flying {
                put(&mut game, player, "Healer's Hawk", Zone::Battlefield)
            } else {
                spawn(&mut game, player, GNOME, Zone::Battlefield)
            };
            recipients.push((id, printed_flying));
        }
        let enemy = put(
            &mut game,
            player.other(),
            "Healer's Hawk",
            Zone::Battlefield,
        );
        let noncreature = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let recipient = recipients[0].0;
        for id in [recipient, noncreature] {
            let flight = put(&mut game, player, "Opt", Zone::Hand);
            cast(&mut game, flight, Some(Target::Card(id)));
            settle(&mut game);
            assert!(game.keywords(id).contains(Keywords::FLYING));
        }
        let counterpart = put(&mut game, player, "Croaking Counterpart", Zone::Hand);
        let copied = game.state.objects.len() as CardId;
        cast(&mut game, counterpart, Some(Target::Card(recipient)));
        settle(&mut game);
        let copy = game.object_view(copied);
        assert!(copy.is_token());
        assert!(copy.has_subtype("Frog"));
        assert!(!copy.keywords.contains(Keywords::FLYING));

        let check = |game: &Game, provider_present, flight_active| {
            Game::limit_next_legality_check(200 * game.state.objects.len());
            let evaluation = game
                .check_work(|| ability_evaluation::evaluate_abilities(game))
                .expect("one conditional grant must scale with the number of permanents");
            Game::limit_next_legality_check(200 * game.state.objects.len());
            game.check_work(|| {
                let query = game.characteristic_query();
                for &(id, printed_flying) in &recipients {
                    let flying = printed_flying || (id == recipient && flight_active);
                    let granted = provider_present && flying;
                    assert_eq!(query.keywords(id).contains(Keywords::FLYING), flying);
                    assert_eq!(
                        query.keywords(id).contains(Keywords::INDESTRUCTIBLE),
                        granted
                    );
                    assert_eq!(
                        evaluation.result.objects[id as usize]
                            .keywords
                            .contains(Keywords::INDESTRUCTIBLE),
                        granted,
                    );
                }
                for id in [source, enemy, noncreature, copied] {
                    assert!(!query.keywords(id).contains(Keywords::INDESTRUCTIBLE));
                    assert!(
                        !evaluation.result.objects[id as usize]
                            .keywords
                            .contains(Keywords::INDESTRUCTIBLE)
                    );
                }
            })
            .expect("characteristic queries must share the conditional grant evaluation");
        };

        check(&game, true, true);
        let mut expired = game.clone();
        expired.state.step = Step::End;
        act(&mut expired, Action::Pass);
        act(&mut expired, Action::Pass);
        assert_eq!(expired.state.active, player.other());
        check(&expired, true, false);

        game.move_object(source, Zone::Exile);
        check(&game, false, true);
    }
}
