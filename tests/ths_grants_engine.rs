//! Static nonmana grants to a controlled creature subtype.
use crate::{
    forks::{aim, branch},
    support::*,
};
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HUMAN_PING: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SubtypeActivation {
            subtype: "Human",
            creatures_only: true,
            controlled_only: true,
            condition: StatValue::Fixed(1),
            ability: 0,
        }],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        one(TargetRule::Any),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};

fn grant(game: &Game, card: CardId, provider: CardId) -> Action {
    Action::AnnounceSubtypeGrant {
        source: game.object_ref(card),
        grantor: game.object_ref(provider),
        ability: 0,
    }
}

#[test]
fn subtype_activation_unlocks_conditional_mana_and_pays_for_tazri() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let tazri = put(&mut g, p, "Tazri, Stalwart Survivor", Zone::Battlefield);
    let knight = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
    let tap = Action::TapGrantedMana {
        card: knight,
        grantor: g.object_ref(tazri),
        production: [1, 0, 0, 0, 0, 0],
    };
    let mill = Action::AnnounceActivate {
        card: tazri,
        ability: 0,
        counter_payment: Counters::default(),
    };
    g.state.players[p.index()].mana = [0, 1, 1, 1, 1, 0];
    reject(&mut g, tap.clone());
    reject(&mut g, mill.clone());
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(g.legal_actions().contains(&tap));
    let mut paying = g.clone();
    branch(&mut paying, mill);
    branch(&mut paying, tap.clone());
    assert_eq!(
        paying.observe(p).mana_lots[0].restriction,
        ManaRestrictionView::BattlefieldCreatureActivation
    );
    pay(&mut paying);
    settle(&mut paying);
    assert!(paying.object_view(tazri).tapped);
    assert!(paying.object_view(knight).tapped);

    g.remove_abilities_exact(
        &[g.object_ref(provider)],
        g.object_ref(tazri),
        p,
        AnimationDuration::EndOfTurn,
    );
    reject(&mut g, tap.clone());
    let later = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(g.legal_actions().contains(&tap));
    g.change_controller(g.object_ref(later), p.other());
    reject(&mut g, tap);
}

#[test]
fn craft_counts_an_unusable_grant_but_respects_ability_loss() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let jewel = put(&mut g, p, "The Enigma Jewel", Zone::Battlefield);
    let knight = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
    g.state.objects[knight as usize].tapped = true;
    for _ in 0..3 {
        put(&mut g, p, "Llanowar Elves", Zone::Graveyard);
    }
    let craft = Action::AnnounceActivate {
        card: jewel,
        ability: 1,
        counter_payment: Counters::default(),
    };
    reject(&mut g, craft.clone());
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(additional_costs::has_craft_activated_ability(&g, knight));
    let grant_for_tapped = grant(&g, knight, first);
    reject(&mut g, grant_for_tapped);
    g.remove_abilities_exact(
        &[g.object_ref(knight)],
        g.object_ref(first),
        p,
        AnimationDuration::EndOfTurn,
    );
    assert!(!additional_costs::has_craft_activated_ability(&g, knight));
    reject(&mut g, craft.clone());
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(additional_costs::has_craft_activated_ability(&g, knight));
    branch(&mut g, craft);
    act(&mut g, Action::BeginOrderedCosts);
    let clause = g
        .observe(p)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Additional && !row.paid)
        .unwrap() as u16;
    act(&mut g, Action::ChooseCastCost { clause });
    let object = g.object_ref(knight);
    branch(&mut g, Action::ChooseAdditionalCost { object });
}

#[test]
fn subtype_grants_count_each_cost_fragment_once_and_recheck_live_prohibitions() {
    // Both fragments share a provider. Visiting it twice would overcharge
    // the activation even after Zirda's reduction.
    const TAX: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(1),
                StaticAbilityFragment::OpponentNonmanaActivationTaxDuringOwnTurn(1),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &HUMAN_PING),
        (Card::from_name("Bear Cub").unwrap(), &TAX),
    ]);
    let p = Player::P1;
    let mut g = scenario(p.other());
    let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let human = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
    put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let ping = grant(&g, human, provider);
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    act(&mut g, Action::Pass);
    assert!(!g.legal_actions().contains(&ping));
    reject(&mut g, ping.clone());
    let mut taxed = g.clone();
    taxed.state.players[p.index()].mana[3] = 3;
    assert!(taxed.legal_actions().contains(&ping));

    let zirda = put(&mut g, p, "Zirda, the Dawnwaker", Zone::Battlefield);
    g.state.players[p.index()].mana[3] = 1;
    assert!(g.legal_actions().contains(&ping));
    let lock = put(&mut g, p.other(), "Clarion Conqueror", Zone::Battlefield);
    assert!(!g.legal_actions().contains(&ping));
    reject(&mut g, ping.clone());
    g.remove_abilities_exact(
        &[g.object_ref(lock)],
        g.object_ref(zirda),
        p,
        AnimationDuration::EndOfTurn,
    );
    branch(&mut g, ping);
    aim(&mut g, Target::Player(p.other()));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(human).tapped);
}

#[test]
fn a_granted_ability_uses_live_color_permissions_of_the_recipient() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    for name in ["Agatha's Soul Cauldron", "Chromatic Orrery"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let human = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
        let ping = grant(&g, human, source);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        reject(&mut g, ping.clone());
        let permission = put(&mut g, p, name, Zone::Battlefield);
        // The Orrery must not be able to fund the ability on its own.
        g.state.objects[permission as usize].tapped = true;
        let mut paid = g.clone();
        branch(&mut paid, ping.clone());
        aim(&mut paid, Target::Player(p.other()));
        pay(&mut paid);
        assert_eq!(paid.state.players[p.index()].mana, [0; 6]);
        assert!(paid.object_view(human).tapped);
        g.change_controller(g.object_ref(permission), p.other());
        assert!(!g.legal_actions().contains(&ping));
        reject(&mut g, ping);
    }
}

#[test]
fn summoning_sick_recipients_share_activation_permission_candidates() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P1;
    for count in [40, 171] {
        let mut g = scenario(p);
        let mut source = 0;
        let mut human = 0;
        for _ in 0..count {
            source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
            human = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
            g.state.objects[human as usize].summoning_sick = true;
        }
        let ping = grant(&g, human, source);
        Game::limit_next_legality_check(300 * g.state.objects.len());
        let menu = g.legal_action_space();
        assert!(
            !menu.manual_actions,
            "activation permissions rescanned {count} providers"
        );
        assert!(
            !menu
                .choices
                .iter()
                .any(|action| matches!(action, Action::AnnounceSubtypeGrant { .. }))
        );
        reject(&mut g, ping.clone());

        let tyvar = put(&mut g, p, "Tyvar, Jubilant Brawler", Zone::Battlefield);
        g.add_counter(tyvar, CounterKind::Loyalty, 3);
        assert!(!g.keywords(human).contains(Keywords::HASTE));
        assert!(g.legal_actions().contains(&ping));
        g.change_controller(g.object_ref(tyvar), p.other());
        reject(&mut g, ping);
    }
}

#[test]
fn standalone_activation_queries_ignore_unrelated_grantors() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    for (sources, recipients) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        let mut g = scenario(p);
        for _ in 0..sources {
            put(&mut g, p, "Hill Giant", Zone::Battlefield);
        }
        let army: Vec<_> = (0..recipients)
            .map(|_| put(&mut g, p, "Youthful Knight", Zone::Battlefield))
            .collect();
        // No outer menu to supply the index. The borrowed query must share
        // its own candidate lists without changing any recipient's price.
        Game::limit_next_legality_check(240 * g.state.objects.len());
        g.check_work(|| {
            let query = g.characteristic_query().with_contributor_index();
            for &id in &army {
                assert!(!query.activation_prohibited(p, id));
                assert!(query.granted_mana_templates(id).is_empty());
                assert_eq!(
                    query.activation_generic_increase_for(p, id, false, false),
                    0
                );
                let discount = query.controlled_activation_discounts(
                    p,
                    id,
                    Some(Card::HillGiant.activation(0)),
                );
                assert_eq!((discount.ordinary, discount.leave_one), (0, 0));
                let cost = cast_origins::activation_payment_cost(
                    &query,
                    p,
                    g.object_ref(id),
                    None,
                    ManaCost::with_symbols(0, &[ChoiceColor::Red]),
                );
                assert_eq!((cost.required, cost.generic), ([0, 0, 0, 1, 0, 0], 0));
            }
        })
        .unwrap_or_else(|| panic!("rescanned {sources} sources for {recipients} recipients"));
    }
}

#[test]
fn static_subtype_grants_only_expand_payable_actions() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    for (sources, recipients) in [(40, 40), (171, 40), (40, 171), (171, 171)] {
        for (name, tapped, payable) in [
            ("Bear Cub", false, true),
            ("Youthful Knight", true, true),
            ("Youthful Knight", false, false),
            ("Youthful Knight", false, true),
        ] {
            let mut g = scenario(p);
            let providers: Vec<_> = (0..sources)
                .map(|_| put(&mut g, p, "Hill Giant", Zone::Battlefield))
                .collect();
            let army: Vec<_> = (0..recipients)
                .map(|_| put(&mut g, p, name, Zone::Battlefield))
                .collect();
            for &card in &army {
                g.state.objects[card as usize].tapped = tapped;
            }
            if !payable {
                g.state.players[p.index()].mana = [0; 6];
            }
            let n = g.state.objects.len();
            let available = name == "Youthful Knight" && !tapped && payable;
            let emitted = if available { sources * recipients } else { 0 };
            Game::limit_next_legality_check(180 * n);
            let layers = g
                .check_work(|| ability_evaluation::evaluate_abilities(&g))
                .unwrap_or_else(|| {
                    panic!("layer six rescanned {sources} providers for {recipients} {name}")
                });
            assert_eq!(
                layers.result.objects[providers[0] as usize].keywords,
                Keywords::NONE
            );
            Game::limit_next_legality_check(300 * n + 10 * emitted);
            let menu = g.legal_action_space();
            assert!(
                !menu.manual_actions,
                "priority rescanned {sources} providers for {recipients} {name} (tapped={tapped}, payable={payable})"
            );
            let mut actual = menu
                .choices
                .iter()
                .filter(|a| matches!(a, Action::AnnounceSubtypeGrant { .. }));
            if available {
                for &card in &army {
                    for &provider in &providers {
                        assert_eq!(actual.next(), Some(&grant(&g, card, provider)));
                    }
                }
            }
            assert_eq!(actual.next(), None);
            for (provider, legal) in [(providers[sources - 1], available), (army[0], false)] {
                let request = grant(&g, army[recipients - 1], provider);
                Game::limit_next_legality_check(300 * n);
                assert_eq!(
                    g.check_work(|| g.visit_requested_actions(Some(&request), |a| a == request)),
                    Some(legal)
                );
            }
        }
    }
}

#[test]
fn surviving_subtype_grants_track_controller_loss_and_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Youthful Knight", Zone::Battlefield);
    let hand = put(&mut g, p, "Youthful Knight", Zone::Hand);
    let old = grant(&g, ally, first);
    assert!(g.legal_actions().contains(&old));
    for invalid in [enemy, hand, first] {
        let action = grant(&g, invalid, first);
        reject(&mut g, action);
    }
    g.remove_abilities_exact(
        &[g.object_ref(ally)],
        g.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let latest = grant(&g, ally, second);
    reject(&mut g, old);
    let visible = g.object_view(ally).abilities.unwrap().grants;
    assert_eq!(visible.len(), 1);
    assert_eq!(visible[0].grantor, g.object_ref(second));
    assert!(g.legal_actions().contains(&latest));
    let mut stolen = g.clone();
    stolen.change_controller(stolen.object_ref(second), p.other());
    reject(&mut stolen, latest.clone());
    assert!(stolen.object_view(enemy).grant_available(
        stolen.object_ref(second),
        Card::HillGiant,
        0,
        None
    ));
    let mut blanked = g.clone();
    blanked.remove_abilities_exact(
        &[blanked.object_ref(second)],
        blanked.object_ref(enemy),
        p.other(),
        AnimationDuration::EndOfTurn,
    );
    reject(&mut blanked, latest.clone());
    g.move_object(second, Zone::Hand);
    g.move_object(second, Zone::Battlefield);
    reject(&mut g, latest);
    assert!(g.legal_actions().contains(&grant(&g, ally, second)));
}

#[test]
fn subtype_grant_uses_the_tapped_creature_as_the_damage_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &HUMAN_PING)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut g, p, "Universal Automaton", Zone::Battlefield);
    let packet = g.activation_packet(p, first, 0);
    g.add_creature_types(&packet, Subject::Source, &["Human"]);
    assert!(g.legal_actions().contains(&grant(&g, first, first)));
    let action = grant(&g, ally, second);
    let mut sick = g.clone();
    sick.state.objects[ally as usize].summoning_sick = true;
    reject(&mut sick, action.clone());
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let life = g.state.players[p.other().index()].life;
    let saved = g.snapshot();
    branch(&mut g, action);
    aim(&mut g, Target::Player(p.other()));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.object_view(ally).tapped);
    assert!(!g.object_view(second).tapped);
    assert_eq!(
        g.state.stack.last().unwrap().source.unwrap().object,
        g.object_ref(ally)
    );
    g.move_object(second, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, life - 1);
    g.restore(&saved).unwrap();
    assert_eq!(g.snapshot(), saved);
}

const KNIGHT_PING: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SubtypeActivation {
            subtype: "Knight",
            creatures_only: true,
            controlled_only: true,
            condition: StatValue::Fixed(1),
            ability: 0,
        }],
    }],
    ..HUMAN_PING
};

#[test]
fn unrelated_or_interleaved_grants_do_not_expand_unpayable_subtype_actions() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &HUMAN_PING),
        (Card::from_name("Bear Cub").unwrap(), &HUMAN_PING),
        (Card::from_name("Runeclaw Bear").unwrap(), &KNIGHT_PING),
    ]);
    let p = Player::P0;
    for other in [
        "Satoru Umezawa",
        "Frondland Felidar",
        "Phenax, God of Deception",
        "Bear Cub",
        "Runeclaw Bear",
    ] {
        for (sources, recipients) in [(40, 171), (171, 40), (171, 171)] {
            let mut g = scenario(p);
            let mut last = 0;
            for i in 0..sources {
                let provider = put(&mut g, p, "Hill Giant", Zone::Battlefield);
                g.state.objects[provider as usize].tapped = true;
                last = provider;
                if i == sources / 2 || (matches!(other, "Bear Cub" | "Runeclaw Bear") && i % 2 == 0)
                {
                    let extra = put(&mut g, p, other, Zone::Battlefield);
                    g.state.objects[extra as usize].tapped = true;
                }
            }
            let mut human = 0;
            for _ in 0..recipients {
                human = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
                g.state.objects[human as usize].tapped = true;
            }
            let n = g.state.objects.len();
            Game::limit_next_legality_check(360 * n);
            let menu = g.legal_action_space();
            assert!(
                !menu.manual_actions,
                "{other} caused repeated work for {sources} grantors and {recipients} tapped creatures"
            );
            assert!(
                !menu
                    .choices
                    .iter()
                    .any(|a| matches!(a, Action::AnnounceSubtypeGrant { .. }))
            );
            let request = grant(&g, human, last);
            for untapped in [false, true] {
                g.state.objects[human as usize].tapped = !untapped;
                Game::limit_next_legality_check(360 * n);
                assert_eq!(
                    g.check_work(|| g.visit_requested_actions(Some(&request), |a| a == request)),
                    Some(untapped),
                    "{other} affected a single subtype activation request"
                );
            }
        }
    }
}

#[test]
fn interleaved_grants_preserve_layer_order_and_source_action_order() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &HUMAN_PING),
        (Card::from_name("Runeclaw Bear").unwrap(), &KNIGHT_PING),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let human = put(&mut g, p, "Youthful Knight", Zone::Battlefield);
    let first = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let god = put(&mut g, p, "Phenax, God of Deception", Zone::Battlefield);
    let knight = put(&mut g, p, "Runeclaw Bear", Zone::Battlefield);
    let last = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let offered = |g: &Game| {
        g.legal_actions()
            .into_iter()
            .filter(|a| {
                matches!(a, Action::AnnounceSubtypeGrant { source, .. }
                | Action::AnnounceCreatureGrant { source, .. } if source.card == human)
            })
            .collect::<Vec<_>>()
    };
    let sources = |g: &Game| {
        g.object_view(human)
            .abilities
            .unwrap()
            .grants
            .into_iter()
            .map(|row| row.grantor.card)
            .collect::<Vec<_>>()
    };
    assert_eq!(sources(&g), [first, god, knight, last]);
    assert_eq!(
        offered(&g),
        [
            grant(&g, human, first),
            Action::AnnounceCreatureGrant {
                source: g.object_ref(human),
                grantor: g.object_ref(god),
                ability: 0,
            },
            grant(&g, human, knight),
            grant(&g, human, last),
        ]
    );
    g.remove_abilities_exact(
        &[g.object_ref(human)],
        g.object_ref(god),
        p,
        AnimationDuration::EndOfTurn,
    );
    let late = put(&mut g, p, "Runeclaw Bear", Zone::Battlefield);
    assert_eq!(sources(&g), [late]);
    assert_eq!(offered(&g), [grant(&g, human, late)]);
    let stale = grant(&g, human, knight);
    reject(&mut g, stale);
}
