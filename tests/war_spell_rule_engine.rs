use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const KASMINA: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellTargetBundleTax {
            kinds: 1 | PLANESWALKER_KIND,
            generic: 2,
        }],
    }],
    ..CardRules::EMPTY
};
const PLANESWALKER_TAX: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellTargetBundleTax {
            kinds: PLANESWALKER_KIND,
            generic: 3,
        }],
    }],
    ..KASMINA
};
const DOUBLE_TARGET: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::opposing_permanent(1 | PLANESWALKER_KIND),
            min: 2,
            max: 2,
        }),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_target_tax_provider_charges_once_for_the_entire_target_bundle() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &KASMINA), (Card::Shock, &DOUBLE_TARGET)]);
    for player in [Player::P0, Player::P1] {
        for providers in [0u32, 1, 2] {
            let mut game = scenario(player);
            let defender = player.other();
            for _ in 0..providers {
                spawn(&mut game, defender, provider, Zone::Battlefield);
            }
            spawn(&mut game, player, provider, Zone::Battlefield);
            let creature = put(&mut game, defender, "Bear Cub", Zone::Battlefield);
            let walker = put(
                &mut game,
                defender,
                "Mu Yanling, Sky Dancer",
                Zone::Battlefield,
            );
            game.add_counter(walker, CounterKind::Loyalty, 5);
            let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
            let announce = Action::AnnounceCast { card: spell };
            game.state.players[player.index()].mana =
                [0, 0, 0, 1, 0, (2 * providers).saturating_sub(1)];
            if providers != 0 {
                reject(&mut game, announce.clone());
            }
            game.state.players[player.index()].mana[5] = 2 * providers;
            act(&mut game, announce);
            for card in [creature, walker] {
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(card),
                    },
                );
            }
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            }
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            assert_eq!(game.state.players[player.index()].life, 21);
        }
    }
}

const DOMRI: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantSpellsCastUncounterableThisTurn { kinds: 1 }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn caster_owned_turn_grant_protects_only_its_matching_cast_spells() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &DOMRI)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let grant = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, grant, None);
        settle(&mut game);
        for (name, destination) in [
            ("Bear Cub", Zone::Battlefield),
            ("Candy Trail", Zone::Graveyard),
        ] {
            let spell = put(&mut game, player, name, Zone::Hand);
            let answer = put(&mut game, player.other(), "Counterspell", Zone::Hand);
            cast(&mut game, spell, None);
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(player.other()));
            cast(&mut game, answer, Some(Target::Spell(spell)));
            settle(&mut game);
            assert_eq!(game.object_view(spell).zone, destination);
        }
        game.state.step = Step::End;
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.active, player.other());
        assert_eq!(game.player_cast_grants_view(player.index()), None);
    }
}

#[test]
fn target_bundle_cost_work_is_bounded_with_more_recipients_and_providers() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let walker_provider = Card::from_name("Mazemind Tome").unwrap();
    let _rules =
        fixture_rules::activate(&[(provider, &KASMINA), (walker_provider, &PLANESWALKER_TAX)]);
    let actor = Player::P0;
    for population in [40, 171] {
        for providers in [1u64, 8] {
            let mut game = scenario(actor);
            let sources: Vec<_> = (0..providers)
                .map(|_| spawn(&mut game, actor.other(), provider, Zone::Battlefield))
                .collect();
            let mut recipients: Vec<_> = (0..population)
                .map(|_| {
                    let id = put(&mut game, actor.other(), "Bear Cub", Zone::Battlefield);
                    BoundTarget {
                        group: 0,
                        target: Target::Card(id),
                        object: Some(game.object_ref(id)),
                    }
                })
                .collect();
            Game::limit_next_legality_check(100 * game.state.objects.len());
            assert_eq!(
                game.check_work(|| game.per_target_adjustments(actor, &recipients, None)),
                Some((2 * providers, 0))
            );
            let walker = put(
                &mut game,
                actor.other(),
                "Mu Yanling, Sky Dancer",
                Zone::Battlefield,
            );
            game.add_counter(walker, CounterKind::Loyalty, 4);
            let specialized = spawn(&mut game, actor.other(), walker_provider, Zone::Battlefield);
            for group in [0, 1] {
                recipients.push(BoundTarget {
                    group,
                    target: Target::Card(walker),
                    object: Some(game.object_ref(walker)),
                });
            }
            Game::limit_next_legality_check(100 * game.state.objects.len());
            assert_eq!(
                game.check_work(|| game.per_target_adjustments(actor, &recipients, None)),
                Some((2 * providers + 3, 0))
            );
            for source in sources {
                game.move_object(source, Zone::Graveyard);
            }
            game.move_object(specialized, Zone::Graveyard);
            Game::limit_next_legality_check(100 * game.state.objects.len());
            assert_eq!(
                game.check_work(|| game.per_target_adjustments(actor, &recipients, None)),
                Some((0, 0))
            );
        }
    }
}

#[test]
fn kasmina_keeps_role_reversal_available_when_the_cheapest_permanent_has_no_partner() {
    let mut game = scenario(Player::P0);
    let player = Player::P0;
    let defender = player.other();
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let kasmina = put(
        &mut game,
        defender,
        "Kasmina, Enigmatic Mentor",
        Zone::Battlefield,
    );
    game.add_counter(kasmina, CounterKind::Loyalty, 5);
    let reversal = put(&mut game, player, "Role Reversal", Zone::Hand);
    game.state.players[player.index()].mana = [0, 2, 0, 1, 0, 2];
    act(&mut game, Action::AnnounceCast { card: reversal });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(forest),
        },
    );
    for card in [own, enemy] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(own).controller, defender);
    assert_eq!(game.object_view(enemy).controller, player);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn casualties_can_fund_two_required_clauses_by_targeting_the_same_permanent() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let kasmina = put(
        &mut game,
        defender,
        "Kasmina, Enigmatic Mentor",
        Zone::Battlefield,
    );
    game.add_counter(kasmina, CounterKind::Loyalty, 5);
    put(
        &mut game,
        defender,
        "Callaphe, Beloved of the Sea",
        Zone::Battlefield,
    );
    let bow = put(&mut game, defender, "Short Bow", Zone::Battlefield);
    let artifact = game.object_ref(bow);
    game.add_characteristics_to(
        &[artifact],
        CharacteristicAddition {
            card_types: 32,
            creature_types: &[],
            colors: 0,
            duration: AnimationDuration::Permanent,
        },
    );
    let creature = put(&mut game, defender, "Solemn Simulacrum", Zone::Battlefield);
    let spell = put(&mut game, player, "Casualties of War", Zone::Hand);
    let mut only_callaphe = game.clone();
    only_callaphe.move_object(kasmina, Zone::Graveyard);
    for (mut game, generic) in [(game, 5), (only_callaphe, 3)] {
        game.state.players[player.index()].mana = [0, 0, 2, 0, 2, generic];
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode: 5 });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(bow),
            },
        );
        for _ in 0..2 {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(creature),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(game.object_view(bow).zone, Zone::Battlefield);
    }
}

#[test]
fn taxed_compatible_roles_do_not_hide_an_affordable_untaxed_pair() {
    for (distinct_tax, life_tax) in [(false, false), (true, false), (false, true), (true, true)] {
        let player = Player::P0;
        let defender = player.other();
        let mut game = scenario(player);
        let cheap_artifact = put(&mut game, defender, "Candy Trail", Zone::Battlefield);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        let island = put(&mut game, defender, "Island", Zone::Battlefield);
        game.state.objects[forest as usize].tapped = true;
        put(&mut game, defender, "Solemn Simulacrum", Zone::Battlefield);
        let kasmina = put(
            &mut game,
            defender,
            "Kasmina, Enigmatic Mentor",
            Zone::Battlefield,
        );
        game.add_counter(kasmina, CounterKind::Loyalty, 5);
        let reversal = put(&mut game, player, "Role Reversal", Zone::Hand);
        if distinct_tax {
            put(
                &mut game,
                defender,
                "Hinata, Dawn-Crowned",
                Zone::Battlefield,
            );
        }
        if life_tax {
            put(
                &mut game,
                defender,
                "Terror of the Peaks",
                Zone::Battlefield,
            );
            game.state.players[player.index()].life = 1;
        }
        game.state.players[player.index()].mana = [0, 2, 0, 1, 0, if distinct_tax { 2 } else { 0 }];
        act(&mut game, Action::AnnounceCast { card: reversal });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(cheap_artifact),
            },
        );
        for card in [forest, island] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(forest).controller, defender);
        assert_eq!(game.object_view(island).controller, player);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

fn finish_life_taxed_role_reversal(game: &mut Game, targets: [CardId; 2]) {
    for card in targets {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    for _ in 0..8 {
        match game.state.pending {
            Pending::Priority => {
                settle(game);
                return;
            }
            Pending::CastCosts { .. } => choose(game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            }),
            Pending::PayCosts { .. } => pay(game),
            ref pending => panic!("unexpected cast choice {pending:?}"),
        }
    }
    panic!("announcement did not finish its costs");
}

#[test]
fn role_reversal_can_fund_two_mana_taxes_after_citadel_life() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Bolas's Citadel", Zone::Battlefield);
    let terror = put(
        &mut game,
        defender,
        "Terror of the Peaks",
        Zone::Battlefield,
    );
    let charix = put(
        &mut game,
        defender,
        "Charix, the Raging Isle",
        Zone::Battlefield,
    );
    let syr = put(
        &mut game,
        defender,
        "Syr Elenora, the Discerning",
        Zone::Battlefield,
    );
    let reversal = put(&mut game, player, "Role Reversal", Zone::Library);
    game.state.players[player.index()].life = 5;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
    act(
        &mut game,
        Action::AnnounceLibraryLife {
            card: reversal,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(terror),
        },
    );
    finish_life_taxed_role_reversal(&mut game, [charix, syr]);
    assert_eq!(game.object_view(reversal).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 2);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn role_reversal_can_replace_each_of_two_separate_life_taxes() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let ashiok = put(
        &mut game,
        player,
        "Ashiok, Wicked Manipulator",
        Zone::Battlefield,
    );
    game.add_counter(ashiok, CounterKind::Loyalty, 5);
    let terrors = [0, 1].map(|_| {
        put(
            &mut game,
            defender,
            "Terror of the Peaks",
            Zone::Battlefield,
        )
    });
    let reversal = put(&mut game, player, "Role Reversal", Zone::Hand);
    game.state.players[player.index()].life = 3;
    game.state.players[player.index()].mana = [0, 2, 0, 1, 0, 0];
    let before = game.state.players[player.index()].library.len();
    act(&mut game, Action::AnnounceCast { card: reversal });
    finish_life_taxed_role_reversal(&mut game, terrors);
    assert_eq!(game.object_view(reversal).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 3);
    assert_eq!(game.state.players[player.index()].library.len(), before - 6);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn role_reversal_does_not_pair_permanents_that_share_only_kindred() {
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let artifact = put(&mut game, defender, "Firdoch Core", Zone::Battlefield);
    let enchantment = put(&mut game, defender, "Boggart Mischief", Zone::Battlefield);
    let reversal = put(&mut game, player, "Role Reversal", Zone::Hand);
    game.state.players[player.index()].mana = [0, 2, 0, 1, 0, 0];
    let announce = Action::AnnounceCast { card: reversal };
    reject(&mut game, announce.clone());

    let kasmina = put(
        &mut game,
        defender,
        "Kasmina, Enigmatic Mentor",
        Zone::Battlefield,
    );
    game.add_counter(kasmina, CounterKind::Loyalty, 5);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let island = put(&mut game, defender, "Island", Zone::Battlefield);
    game.state.objects[forest as usize].tapped = true;
    act(&mut game, announce);
    for card in [artifact, enchantment] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    for card in [forest, island] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(forest).controller, defender);
    assert_eq!(game.object_view(island).controller, player);
    assert_eq!(game.object_view(artifact).controller, defender);
    assert_eq!(game.object_view(enchantment).controller, defender);
}

#[test]
fn countering_uses_the_spell_controllers_live_graveyard_after_responses() {
    use rustmage_core::cards::authored::CardExtras;
    const GRAVEYARD_PROTECTION: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
            &[Instruction::damage(4)],
        ),
        extras: &CardExtras {
            uncounterable_stat_minimum: Some((
                StatValue::Count(CountFilter::in_your_graveyard(INSTANT_KIND | SORCERY_KIND)),
                2,
            )),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &GRAVEYARD_PROTECTION)]);
    let caster = Player::P0;
    let opponent = caster.other();
    for (shrink, resolves) in [(false, true), (true, false)] {
        let mut game = scenario(caster);
        let grave = put(&mut game, caster, "Shock", Zone::Graveyard);
        put(&mut game, caster, "Forest", Zone::Graveyard);
        put(&mut game, opponent, "Shock", Zone::Graveyard);
        put(&mut game, opponent, "Island", Zone::Library);
        if shrink {
            put(&mut game, caster, "Divination", Zone::Graveyard);
        }
        let spell = put(&mut game, caster, spell.name(), Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(opponent)));
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(opponent));
        let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
        cast(&mut game, counter, Some(Target::Spell(spell)));
        if shrink {
            assert_eq!(game.actor(), Some(opponent));
            let answer = put(&mut game, opponent, "Cremate", Zone::Hand);
            cast(&mut game, answer, Some(Target::Card(grave)));
        } else {
            act(&mut game, Action::Pass);
            assert_eq!(game.actor(), Some(caster));
            let creature = put(&mut game, caster, "Bear Cub", Zone::Battlefield);
            let answer = put(&mut game, caster, "Unsummon", Zone::Hand);
            cast(&mut game, answer, Some(Target::Card(creature)));
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[opponent.index()].life,
            if resolves { 16 } else { 20 }
        );
    }
}
