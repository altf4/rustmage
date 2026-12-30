//! Exact permanent and enchanted-player prices on spells only.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentSpellsTargetingSourceReduction(1)],
    }],
    ..CardRules::EMPTY
};
const PLAYER_AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::PLAYER)),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledSpellsTargetingEnchantedPlayerReduction(1)],
    }],
    extras: &CardExtras {
        enchant_player: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const REPEATED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};
const OPTIONAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Any,
            min: 0,
            max: 2,
        }),
        &[Instruction::DamageAllTargetsScaled(AmountValue::Fixed(1))],
    ),
    ..CardRules::EMPTY
};
const SINGLE: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::gain_life(1)]),
    ..CardRules::EMPTY
};
const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const ONE_BLUE: Mana = [0, 1, 0, 0, 0, 1];

fn target(target: Target) -> Action {
    Action::ChooseTarget { target }
}

fn fork(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let saved = game.snapshot();
    let mut other = game.clone();
    other.apply_index(actor, game.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), other.snapshot());
    other.restore(&saved).unwrap();
    act(&mut other, action);
    assert_eq!(game.snapshot(), other.snapshot());
}

#[test]
fn distinct_opposing_sources_discount_once_across_target_groups() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &SOURCE), (Card::Divination, &REPEATED)]);
    for player in [Player::P0, Player::P1] {
        let enemy = player.other();
        let mut game = scenario(player);
        let plain = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
        let first = spawn(&mut game, enemy, Card::HillGiant, Zone::Battlefield);
        let second = spawn(&mut game, enemy, Card::HillGiant, Zone::Battlefield);
        let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
        let cast = Action::AnnounceCast { card: spell };
        game.state.players[player.index()].mana = BLUE;
        let mut one = game.clone();
        one.record_control(one.object_ref(second), player, None);
        reject(&mut one, cast.clone());
        one.state.players[player.index()].mana = ONE_BLUE;
        act(&mut one, cast.clone());
        let mut wrong = one.clone();
        act(&mut wrong, target(Target::Card(second)));
        reject(&mut wrong, target(Target::Card(plain)));
        act(&mut wrong, target(Target::Card(first)));
        assert_eq!(wrong.mana_payment_domain().unwrap().generic, 1);
        act(&mut one, target(Target::Card(first)));
        act(&mut one, target(Target::Card(first)));
        assert_eq!(one.mana_payment_domain().unwrap().generic, 1);
        pay(&mut one);
        settle(&mut one);
        assert_eq!(one.state.players[player.index()].mana, [0; 6]);

        let mut missing_color = game.clone();
        missing_color.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
        reject(&mut missing_color, cast.clone());
        act(&mut game, cast);
        reject(&mut game, target(Target::Card(plain)));
        fork(&mut game, target(Target::Card(first)));
        reject(&mut game, target(Target::Card(first)));
        fork(&mut game, target(Target::Card(second)));
        assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
        act(&mut game, Action::PayCosts { payment: BLUE });
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

#[test]
fn enchanted_player_price_applies_to_its_controllers_spell_and_optional_targets() {
    let curse = Card::from_name("Curse of the Bloody Tome").unwrap();
    let _scope = fixture_rules::activate(&[(curse, &PLAYER_AURA), (Card::Divination, &OPTIONAL)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let enemy = player.other();
        let plain = put(&mut game, enemy, "Bear Cub", Zone::Battlefield);
        let [first, second] = [(); 2].map(|_| {
            let aura = spawn(&mut game, player, curse, Zone::Hand);
            cast(&mut game, aura, Some(Target::Player(enemy)));
            settle(&mut game);
            assert_eq!(game.object_view(aura).attached_to_player, Some(enemy));
            aura
        });
        let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
        let cast = Action::AnnounceCast { card: spell };
        game.state.players[player.index()].mana = BLUE;
        let mut stolen = game.clone();
        stolen.record_control(stolen.object_ref(second), enemy, None);
        reject(&mut stolen, cast.clone());
        let mut departed = game.clone();
        departed.move_object(first, Zone::Graveyard);
        reject(&mut departed, cast.clone());
        departed.state.players[player.index()].mana = ONE_BLUE;
        act(&mut departed, cast.clone());
        act(&mut departed, target(Target::Player(enemy)));
        act(&mut departed, Action::FinishTargets);
        assert_eq!(departed.mana_payment_domain().unwrap().generic, 1);
        departed.move_object(second, Zone::Graveyard);
        pay(&mut departed);
        settle(&mut departed);
        assert_eq!(departed.state.players[enemy.index()].life, 19);

        act(&mut game, cast);
        reject(&mut game, Action::FinishTargets);
        act(&mut game, target(Target::Card(plain)));
        reject(&mut game, Action::FinishTargets);
        reject(&mut game, target(Target::Player(player)));
        fork(&mut game, target(Target::Player(enemy)));
        act(&mut game, Action::PayCosts { payment: BLUE });
        settle(&mut game);
        assert_eq!(game.object_view(plain).damage, 1);
        assert_eq!(game.state.players[enemy.index()].life, 19);
    }
}

#[test]
fn a_shared_player_must_not_consume_the_only_discount_for_a_later_clause() {
    let curse = Card::from_name("Curse of the Bloody Tome").unwrap();
    let _scope = fixture_rules::activate(&[(curse, &PLAYER_AURA), (Card::HillGiant, &SOURCE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..2 {
        let aura = spawn(&mut g, p, curse, Zone::Hand);
        cast(&mut g, aura, Some(Target::Player(p.other())));
        settle(&mut g);
    }
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Lorehold Command", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 1, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseMode { mode: 1 });
    reject(&mut g, target(Target::Player(p.other())));
    act(&mut g, target(Target::Card(giant)));
    reject(&mut g, target(Target::Player(p)));
    act(&mut g, target(Target::Player(p.other())));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 23);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
}

#[test]
fn a_payable_life_fee_is_a_valid_alternative_to_an_unpayable_mana_fee() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let dragon = put(&mut g, p.other(), "Terror of the Peaks", Zone::Battlefield);
    g.state.objects[dragon as usize].tapped = true;
    let spell = put(&mut g, p, "Seized from Slumber", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    let mut short = g.clone();
    short.state.players[p.index()].life = 2;
    reject(&mut short, Action::AnnounceCast { card: spell });
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(Target::Card(giant)));
    act(&mut g, target(Target::Card(dragon)));
    pay(&mut g);
    assert_eq!(g.state.pending, Pending::CastCosts { player: p });
    choose(&mut g, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 17);
    assert_eq!(g.object_view(dragon).zone, Zone::Graveyard);
}

#[test]
fn a_spell_reduction_can_be_larger_than_a_discounted_creatures_savings() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P0;
    for (name, recipient, generic) in [
        ("Price of Fame", "Killian, Ink Duelist", 1),
        ("Whack", "Serra Angel", 0),
    ] {
        let mut g = scenario(p);
        let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, p.other(), recipient, Zone::Battlefield);
        let spell = put(&mut g, p, name, Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, generic];
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(&mut g, target(Target::Card(giant)));
        act(&mut g, target(Target::Card(other)));
        assert_eq!(g.mana_payment_domain().unwrap().generic, generic);
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn second_required_target_uses_only_the_discounts_that_remain() {
    let curse = Card::from_name("Curse of the Bloody Tome").unwrap();
    let _scope = fixture_rules::activate(&[(curse, &PLAYER_AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = spawn(&mut g, p, curse, Zone::Hand);
    cast(&mut g, aura, Some(Target::Player(p.other())));
    settle(&mut g);
    let creature = put(&mut g, p, "Killian, Ink Duelist", Zone::Battlefield);
    let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Furious Reprisal", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, target(Target::Card(creature)));
    reject(&mut g, target(Target::Card(other)));
    act(&mut g, target(Target::Player(p.other())));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

#[test]
fn a_larger_creature_discount_can_be_the_only_payable_target() {
    let curse = Card::from_name("Curse of the Bloody Tome").unwrap();
    let _scope = fixture_rules::activate(&[(curse, &PLAYER_AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = spawn(&mut g, p, curse, Zone::Hand);
    cast(&mut g, aura, Some(Target::Player(p.other())));
    settle(&mut g);
    let creature = put(&mut g, p, "Killian, Ink Duelist", Zone::Battlefield);
    let spell = put(&mut g, p, "Improvised Weaponry", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(Target::Player(p.other())));
    act(&mut g, target(Target::Card(creature)));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn a_creature_surcharge_outweighs_the_discount_on_that_one_recipient() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let stone = put(&mut g, p.other(), "Mind Stone", Zone::Battlefield);
    let spell = put(&mut g, p, "Vanish into Eternity", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    let mut more = g.clone();
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(Target::Card(giant)));
    fork(&mut g, target(Target::Card(stone)));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(stone).zone, Zone::Exile);
    more.state.players[p.index()].mana = [1, 0, 0, 0, 0, 4];
    act(&mut more, Action::AnnounceCast { card: spell });
    act(&mut more, target(Target::Card(giant)));
    assert_eq!(more.mana_payment_domain().unwrap().generic, 4);
    pay(&mut more);
    settle(&mut more);
    assert_eq!(more.object_view(giant).zone, Zone::Exile);
}

#[test]
fn a_discounted_optional_second_player_still_costs_two_colored_symbols() {
    let curse = Card::from_name("Curse of the Bloody Tome").unwrap();
    let _scope = fixture_rules::activate(&[(curse, &PLAYER_AURA)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let aura = spawn(&mut g, p, curse, Zone::Hand);
    cast(&mut g, aura, Some(Target::Player(p.other())));
    settle(&mut g);
    let spell = put(&mut g, p, "Officious Interrogation", Zone::Hand);
    g.state.players[p.index()].mana = [1, 1, 0, 0, 0, 0];
    act(&mut g, Action::AnnounceCast { card: spell });
    fork(&mut g, target(Target::Player(p)));
    reject(&mut g, target(Target::Player(p.other())));
    act(&mut g, Action::FinishTargets);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn exact_target_reductions_share_price_classes_across_wide_menus() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &SOURCE), (Card::Divination, &SINGLE)]);
    let actor = Player::P1;
    for (ordinary, providers) in [(8, 8), (80, 8), (8, 80), (80, 80)] {
        let mut game = scenario(actor);
        let plain: Vec<_> = (0..ordinary)
            .map(|_| put(&mut game, actor.other(), "Bear Cub", Zone::Battlefield))
            .collect();
        let discounted: Vec<_> = (0..providers)
            .map(|_| spawn(&mut game, actor.other(), Card::HillGiant, Zone::Battlefield))
            .collect();
        let spell = spawn(&mut game, actor, Card::Divination, Zone::Hand);
        game.state.players[actor.index()].mana = BLUE;
        let land = put(&mut game, actor, "Forest", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        Game::take_target_payment_proofs();
        Game::limit_next_legality_check(2048 * game.state.objects.len());
        let menu = game.legal_action_space();
        let proofs = Game::take_target_payment_proofs();
        assert!(!menu.manual_actions);
        assert_eq!(proofs, 2);
        let offered = menu
            .choices
            .iter()
            .filter_map(|a| match a {
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => Some(*id),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(offered, discounted);
        reject(&mut game, target(Target::Card(plain[0])));
        assert_eq!(Game::take_target_payment_proofs(), 1);
        act(&mut game, target(Target::Card(*discounted.last().unwrap())));
        act(&mut game, Action::TapMana { card: land });
        assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
    }
}

#[test]
fn mixing_printed_and_provider_discounts_has_bounded_quote_classes() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P1;
    for width in [40, 171] {
        let mut g = scenario(p);
        let killian = put(&mut g, p, "Killian, Ink Duelist", Zone::Battlefield);
        let mut allowed = vec![killian];
        for _ in 0..width {
            put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            allowed.push(put(&mut g, p.other(), "Hill Giant", Zone::Battlefield));
        }
        let spell = put(&mut g, p, "Price of Fame", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        act(&mut g, Action::AnnounceCast { card: spell });
        Game::take_target_payment_proofs();
        Game::limit_next_legality_check(2048 * g.state.objects.len());
        let menu = g.legal_action_space();
        let proofs = Game::take_target_payment_proofs();
        assert!(proofs <= 3, "{proofs} funding checks for width {width}");
        assert!(!menu.manual_actions);
        let offered = menu
            .choices
            .iter()
            .filter_map(|a| match a {
                Action::ChooseTarget {
                    target: Target::Card(id),
                } => Some(*id),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(offered, allowed);
    }
}

#[test]
fn optional_and_repeated_targets_share_only_interchangeable_discount_quotes() {
    for (plan, rules) in [("optional", &OPTIONAL), ("repeated", &REPEATED)] {
        let _scope =
            fixture_rules::activate(&[(Card::HillGiant, &SOURCE), (Card::Divination, rules)]);
        let p = Player::P1;
        for width in [40, 171] {
            let mut game = scenario(p);
            let mut discounted = Vec::new();
            for _ in 0..width {
                put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
                discounted.push(spawn(
                    &mut game,
                    p.other(),
                    Card::HillGiant,
                    Zone::Battlefield,
                ));
            }
            let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
            game.state.players[p.index()].mana = BLUE;
            act(&mut game, Action::AnnounceCast { card: spell });
            for pick in 0..2 {
                Game::take_target_payment_proofs();
                Game::limit_next_legality_check(2048 * game.state.objects.len());
                let menu = game.legal_action_space();
                let proofs = Game::take_target_payment_proofs();
                assert!(
                    !menu.manual_actions,
                    "{plan}, width {width}, pick {pick}, proofs {proofs}"
                );
                assert!(proofs <= 4, "{proofs} funding checks for width {width}");
                let offered = menu
                    .choices
                    .iter()
                    .filter_map(|a| match a {
                        Action::ChooseTarget {
                            target: Target::Card(id),
                        } => Some(*id),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(offered, discounted[pick..]);
                act(&mut game, target(Target::Card(discounted[pick])));
            }
            pay(&mut game);
            settle(&mut game);
        }
    }
}

#[test]
fn only_live_source_text_discounts_the_exact_object_and_never_activations() {
    const ABILITY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost {
                generic: 1,
                colored: BLUE,
            }),
            one(TargetRule::CREATURE),
            &[Instruction::gain_life(2)],
        )],
        ..CardRules::EMPTY
    };
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &SOURCE), (Card::GrizzlyBears, &ABILITY)]);
    let actor = Player::P0;
    let mut game = scenario(actor);
    let victim = spawn(&mut game, actor.other(), Card::HillGiant, Zone::Battlefield);
    let ability = spawn(&mut game, actor, Card::GrizzlyBears, Zone::Battlefield);
    let spell = put(&mut game, actor, "Pacifism", Zone::Hand);
    let price = |game: &Game, bound| game.per_target_adjustments(actor, &[bound], None);
    let old = game.bind_target(Target::Card(victim));
    assert_eq!(price(&game, old), (0, 1));
    game.move_object(victim, Zone::Exile);
    game.move_object(victim, Zone::Battlefield);
    assert_eq!(price(&game, old), (0, 0));
    let current = game.bind_target(Target::Card(victim));
    assert_eq!(price(&game, current), (0, 1));
    assert_eq!(
        game.per_target_adjustments(actor, &[current], Some(current.target)),
        (0, 1)
    );
    let mut blanked = game.clone();
    let splendor = put(&mut blanked, actor, "Overwhelming Splendor", Zone::Hand);
    cast(&mut blanked, splendor, Some(Target::Player(actor.other())));
    settle(&mut blanked);
    assert_eq!(price(&blanked, current), (0, 0));
    let white = [1, 0, 0, 0, 0, 0];
    blanked.state.players[actor.index()].mana = white;
    reject(&mut blanked, Action::AnnounceCast { card: spell });
    game.state.players[actor.index()].mana = BLUE;
    let activate = |payment| Action::Activate {
        card: ability,
        ability: 0,
        target: Some(current.target),
        payment,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate(BLUE));
    game.state.players[actor.index()].mana = ONE_BLUE;
    act(&mut game, activate(ONE_BLUE));
    settle(&mut game);
    assert_eq!(game.state.players[actor.index()].life, 22);
    game.state.players[actor.index()].mana = white;
    cast(&mut game, spell, Some(current.target));
    settle(&mut game);
    assert_eq!(game.object_view(spell).attached_to, current.object);
    assert_eq!(game.state.players[actor.index()].mana, [0; 6]);
}
