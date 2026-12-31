use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const PROTECT: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["First", "Second"])),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::EntryMode(1),
            StaticAbilityFragment::OpponentSpellTargetingControllerOrPermanentTax(2),
        ],
    }],
    ..CardRules::EMPTY
};

const BOTH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::OPPONENT),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn provider_charges_once_for_player_and_permanent_even_across_groups() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _fixture = fixture_rules::activate(&[(provider, &PROTECT), (Card::Shock, &BOTH)]);
    for providers in [0, 1, 2] {
        let mut game = scenario(P);
        for (player, mode) in [(Q, 0), (P, 1)]
            .into_iter()
            .chain(std::iter::repeat_n((Q, 1), providers))
        {
            let id = spawn(&mut game, player, provider, Zone::Battlefield);
            game.set_entry_value(game.object_ref(id), EntryChoiceValue::NamedMode(mode));
        }
        let creature = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
        let card = spawn(&mut game, P, Card::Shock, Zone::Hand);
        let generic = 2 * providers as u32;
        game.state.players[0].mana = [0, 0, 0, 1, 0, generic.saturating_sub(1)];
        if providers > 0 {
            reject(&mut game, Action::AnnounceCast { card });
        }
        game.state.players[0].mana[5] = generic;
        for second in [Target::Card(creature), Target::Player(Q), Target::Player(P)] {
            let mut branch = game.clone();
            announce(&mut branch, card, &[Target::Player(Q), second]);
            settle(&mut branch);
            assert_eq!(branch.state.players[0].mana, [0; 6]);
            assert_eq!(branch.state.players[0].life, 21);
        }
    }
}

#[test]
fn protected_player_and_permanents_are_filtered_without_suppressing_unprotected_targets() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _fixture = fixture_rules::activate(&[(provider, &PROTECT)]);
    let mut game = scenario(P);
    let id = spawn(&mut game, Q, provider, Zone::Battlefield);
    game.set_entry_value(game.object_ref(id), EntryChoiceValue::NamedMode(1));
    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = spawn(&mut game, P, Card::Shock, Zone::Hand);
    game.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::AnnounceCast { card });
    for target in [Target::Card(other), Target::Player(Q)] {
        reject(&mut game, Action::ChooseTarget { target });
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[0].life, 18);
}

#[test]
fn a_paid_sorcery_activation_needs_the_owners_public_exile_incarnation() {
    const RETURN: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility {
            sorcery: true,
            origin: ActivationOrigin::Exile,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::BLUE),
                &[Instruction::ReturnExiledSourceTapped],
            )
        }],
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Bear Cub").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &RETURN)]);
    let mut game = scenario(P);
    let card = spawn(&mut game, P, definition, Zone::Exile);
    let other = spawn(&mut game, Q, definition, Zone::Exile);
    let start = |card| Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, start(other));
    let mut hidden = game.clone();
    hidden.remember_face_down_exile(hidden.object_ref(card), 1, None);
    reject(&mut hidden, start(card));
    game.state.step = Step::Upkeep;
    reject(&mut game, start(card));
    game.state.step = Step::Main1;
    game.state.players[0].mana = [0; 6];
    reject(&mut game, start(card));
    game.state.players[0].mana[1] = 1;
    act(&mut game, start(card));
    pay(&mut game);
    let mut stale = game.clone();
    stale.move_object(card, Zone::Graveyard);
    stale.move_object(card, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(card).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert!(game.object_view(card).tapped);
    assert_eq!(game.state.players[0].mana, [0; 6]);
}

#[test]
fn random_reveal_publishes_exactly_one_card_then_hits_both_recipients() {
    const REVEAL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::CREATURE),
            &[Instruction::DamageTargetAndControllerByRandomHandManaValue],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::Shock, &REVEAL)]);
    let mut game = scenario(P);
    let target = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    let mut empty = game.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[1].life, 20);
    let a = put(&mut game, Q, "Bear Cub", Zone::Hand);
    let b = put(&mut game, Q, "Hill Giant", Zone::Hand);
    let mut fork = game.clone();
    settle(&mut game);
    settle(&mut fork);
    assert_eq!(game.snapshot(), fork.snapshot());
    let view = game.observe(P);
    let revealed: Vec<_> = [a, b]
        .into_iter()
        .filter(|&id| view.known_hand.contains(&game.object_ref(id)))
        .collect();
    assert_eq!(revealed.len(), 1);
    let amount = if revealed[0] == a { 2 } else { 4 };
    assert_eq!(game.state.players[1].life, 20 - amount);
    assert_eq!(game.object_view(target).damage, amount);
    assert_eq!(game.object_view(revealed[0]).zone, Zone::Hand);
}

const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::attached(StatValue::ControlledAurasOnCreatures, 1, 1),
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn aura_scaling_counts_each_controlled_aura_on_either_players_creature() {
    let definition = Card::from_name("Ethereal Armor").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &AURA)]);
    let mut game = scenario(P);
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let first = spawn(&mut game, P, definition, Zone::Battlefield);
    let second = spawn(&mut game, P, definition, Zone::Battlefield);
    let theirs = spawn(&mut game, Q, definition, Zone::Battlefield);
    for (aura, target) in [(first, bear), (second, other), (theirs, other)] {
        game.state.objects[aura as usize].attached_to = Some(game.object_ref(target));
    }
    assert_eq!(stats(&game, bear), (4, 4));
    let mut stacked = game.clone();
    stacked.state.objects[second as usize].attached_to = Some(stacked.object_ref(bear));
    assert_eq!(stats(&stacked, bear), (6, 6));
    game.move_object(second, Zone::Graveyard);
    assert_eq!(stats(&game, bear), (3, 3));
}

#[test]
fn indexed_modifiers_keep_stacked_auras_self_bonuses_and_shared_providers() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &AURA)]);
    let mut game = scenario(P);
    let bearer = put(&mut game, P, "Rat Colony", Zone::Battlefield);
    let other = put(&mut game, P, "Rat Colony", Zone::Battlefield);
    let first = spawn(&mut game, P, aura, Zone::Battlefield);
    put(&mut game, P, "Glorious Anthem", Zone::Battlefield);
    let second = spawn(&mut game, P, aura, Zone::Battlefield);
    let third = spawn(&mut game, P, aura, Zone::Battlefield);
    let current = game.object_ref(bearer);
    let mut stale = current;
    stale.generation += 1;
    for (id, target) in [(first, current), (second, current), (third, stale)] {
        game.state.objects[id as usize].attached_to = Some(target);
    }
    let query = game.characteristic_query().with_stat_provider_index();
    for (id, expected) in [(bearer, (8, 6)), (other, (4, 2))] {
        assert_eq!(stats(&game, id), expected);
        let indexed = query.stats(id);
        assert_eq!((indexed.power, indexed.toughness), expected);
    }
}

#[test]
fn repeated_aura_modifiers_and_controller_taxes_share_one_inventory_per_query() {
    let aura = Card::from_name("Ethereal Armor").unwrap();
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PROTECT), (aura, &AURA)]);
    for (population, providers) in [(40, 1), (40, 8), (171, 8), (171, 171)] {
        let mut game = scenario(P);
        let recipients: Vec<_> = (0..population)
            .map(|_| {
                let id = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
                BoundTarget {
                    target: Target::Card(id),
                    group: 0,
                    object: Some(game.object_ref(id)),
                }
            })
            .collect();
        let mut sources = Vec::new();
        for bound in &recipients[..providers] {
            let id = spawn(&mut game, P, aura, Zone::Battlefield);
            game.state.objects[id as usize].attached_to = bound.object;
            let tax = spawn(&mut game, Q, provider, Zone::Battlefield);
            game.set_entry_value(game.object_ref(tax), EntryChoiceValue::NamedMode(1));
            sources.push(tax);
        }
        Game::take_layered_stat_work();
        Game::limit_next_legality_check(200 * game.state.objects.len());
        game.check_work(|| {
            let query = game.characteristic_query();
            for (index, recipient) in recipients.iter().enumerate() {
                let stats = query.stats(recipient.object.unwrap().card);
                let n = if index < providers {
                    2 + providers as i128
                } else {
                    2
                };
                assert_eq!((stats.power, stats.toughness), (n, n));
            }
        })
        .expect("bounded Aura inventory");
        let (visits, _) = Game::take_layered_stat_work();
        // One initial scan of both sets of providers, then each Aura only
        // for its bearer. The count is independent of unenchanted creatures.
        assert!(
            visits <= 3 * providers,
            "{visits} visits for {providers} Auras"
        );
        for extra in [None, Some(Target::Player(Q))] {
            ability_world::TEST_ENTRY_READS.set(0);
            Game::limit_next_legality_check(100 * game.state.objects.len());
            assert_eq!(
                game.check_work(|| game.per_target_adjustments(P, &recipients, extra)),
                Some((2 * providers as u64, 0))
            );
            let reads = ability_world::TEST_ENTRY_READS.replace(0);
            assert!(
                reads <= providers,
                "{reads} mode reads for {providers} providers"
            );
        }
        for tax in sources {
            game.move_object(tax, Zone::Graveyard);
        }
        assert_eq!(game.per_target_adjustments(P, &recipients, None), (0, 0));
    }
}

#[test]
fn entry_modes_do_not_multiply_color_and_exact_permanent_bonus_work() {
    let provider = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &PROTECT)]);
    let mut game = scenario(P);
    let mut bears = Vec::new();
    for _ in 0..128 {
        let mode = spawn(&mut game, Q, provider, Zone::Battlefield);
        game.set_entry_value(game.object_ref(mode), EntryChoiceValue::NamedMode(1));
        bears.push(put(&mut game, Q, "Bear Cub", Zone::Battlefield));
    }
    let banner = put(&mut game, Q, "Heraldic Banner", Zone::Battlefield);
    game.set_entry_value(
        game.object_ref(banner),
        EntryChoiceValue::Color(ChoiceColor::Green),
    );
    let pitlord = put(&mut game, Q, "Tyrannical Pitlord", Zone::Battlefield);
    let chosen = bears[0];
    game.set_entry_value(
        game.object_ref(pitlord),
        EntryChoiceValue::Object(game.object_ref(chosen)),
    );

    let query = game.characteristic_query();
    Game::limit_next_legality_check(100 * game.state.objects.len());
    game.check_work(|| {
        for id in bears {
            let stats = query.stats(id);
            let bonus = if id == chosen { 3 } else { 0 };
            assert_eq!((stats.power, stats.toughness), (3 + bonus, 2 + bonus));
        }
    })
    .expect("only the two actual stat providers apply");
    game.move_object(chosen, Zone::Exile);
    game.move_object(chosen, Zone::Battlefield);
    assert_eq!(stats(&game, chosen), (3, 2));
}

#[test]
fn active_player_target_checks_live_control_for_either_caster() {
    const TAP: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::permanent(
                CREATURE_KIND,
                TargetRelation::ActivePlayer,
            )),
            &[Instruction::Tap(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::Shock, &TAP)]);
    for active in [P, Q] {
        let mut game = scenario(active);
        let legal = put(&mut game, active, "Bear Cub", Zone::Battlefield);
        let other = put(&mut game, active.other(), "Hill Giant", Zone::Battlefield);
        let card = spawn(&mut game, P, Card::Shock, Zone::Hand);
        if active != P {
            act(&mut game, Action::Pass);
        }
        act(&mut game, Action::AnnounceCast { card });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(other),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(legal),
            },
        );
        pay(&mut game);
        let mut stolen = game.clone();
        stolen.change_controller(stolen.object_ref(legal), active.other());
        settle(&mut stolen);
        assert!(!stolen.object_view(legal).tapped);
        settle(&mut game);
        assert!(game.object_view(legal).tapped);
        assert!(!game.object_view(other).tapped);
    }
}
