//! Target-dependent spell costs and cast/target event dispatch.

use crate::support::*;
use rustmage as _;
use rustmage_core::{
    ability_world::CharacteristicWorld,
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const STRIVE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[Instruction::Tap(Subject::Targets)],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn choose(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn strive_keeps_affordable_prefixes_when_more_targets_require_colored_mana() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &STRIVE)]);
    let mut game = scenario(P);
    let hinata = put(&mut game, P, "Hinata, Dawn-Crowned", Zone::Battlefield);
    let first = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let card = spawn(&mut game, P, opt, Zone::Hand);
    // The generic reduction can pay all generic mana up to two targets.
    // A third target needs another blue and another generic mana.
    for count in 1..=2 {
        let mut branch = game.clone();
        branch.state.players[P.index()].mana = [0, count, 0, 0, 0, 0];
        act(&mut branch, Action::AnnounceCast { card });
        let mut zero = branch.clone();
        act(&mut zero, Action::FinishTargets);
        pay(&mut zero);
        settle(&mut zero);
        assert_eq!(zero.state.players[P.index()].mana[1], count - 1);
        act(&mut branch, choose(first));
        reject(&mut branch, choose(first));
        if count == 2 {
            act(&mut branch, choose(second));
        } else {
            reject(&mut branch, choose(second));
        }
        reject(&mut branch, choose(hinata));
        act(&mut branch, Action::FinishTargets);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.state.players[P.index()].mana, [0; 6]);
        assert!(branch.object_view(first).tapped);
        assert_eq!(branch.object_view(second).tapped, count == 2);
        assert!(!branch.object_view(hinata).tapped);
    }
}

const DISCOUNT: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledInstantSorceryReductionPerTargetCreature(1)],
    }],
    ..CardRules::EMPTY
};
const HERO: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Targeted {
                filter: &CastFilter::Any,
                target: CastTarget::Source,
            },
            ordinal: None,
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
const PAIR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::Object(ObjectTarget::ANY)); 2]),
        &[Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};
const U: Mana = [0, 1, 0, 0, 0, 0];

fn fork(game: &mut Game, action: Action) {
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let before = game.snapshot();
    let mut branch = game.clone();
    branch.apply_index(actor, game.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(branch.snapshot(), game.snapshot());
    branch.restore(&before).unwrap();
    act(&mut branch, action);
    assert_eq!(branch.snapshot(), game.snapshot());
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn per_creature_prices_count_distinct_creatures_and_heroic_sees_one_spell() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &DISCOUNT),
        (bear, &HERO),
        (Card::Divination, &PAIR),
    ]);
    let mut game = scenario(P);
    let first = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let hero = spawn(&mut game, P, bear, Zone::Battlefield);
    let enemy = spawn(&mut game, Q, bear, Zone::Battlefield);
    let artifact = put(&mut game, P, "Short Sword", Zone::Battlefield);
    let hybrid = put(&mut game, Q, "Ornithopter", Zone::Battlefield);
    let spell = spawn(&mut game, P, Card::Divination, Zone::Hand);
    game.state.players[P.index()].mana = U;
    let mut one = game.clone();
    fork(&mut one, Action::AnnounceCast { card: spell });
    reject(&mut one, choose(artifact));
    fork(&mut one, choose(hero));
    reject(&mut one, choose(hero));
    reject(&mut one, choose(artifact));
    for other in [hybrid, first, enemy] {
        let mut branch = one.clone();
        fork(&mut branch, choose(other));
        assert_eq!(branch.mana_payment_domain().unwrap().generic, 0);
        branch.move_object(first, Zone::Graveyard);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.state.players[P.index()].life, 22);
        assert_eq!(branch.state.players[Q.index()].life, 20);
    }

    let second = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let mut stolen = game.clone();
    stolen.record_control(stolen.object_ref(second), Q, None);
    act(&mut stolen, Action::AnnounceCast { card: spell });
    act(&mut stolen, choose(hero));
    reject(&mut stolen, choose(hero));
    fork(&mut game, Action::AnnounceCast { card: spell });
    fork(&mut game, choose(hero));
    fork(&mut game, choose(hero));
    pay(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 22);
}

#[test]
fn auras_and_activations_do_not_get_the_instant_sorcery_reduction() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &DISCOUNT)]);
    let mut game = scenario(P);
    spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, P, "Pacifism", Zone::Hand);
    let card = put(&mut game, P, "Icy Manipulator", Zone::Battlefield);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: aura });
    game.state.players[P.index()].mana = [0; 6];
    reject(
        &mut game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn wide_strive_shares_price_proofs_and_indexes_exact_heroic_sources() {
    let bear = Card::from_name("Bear Cub").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &DISCOUNT),
        (bear, &HERO),
        (Card::Divination, &STRIVE),
    ]);
    for width in [8usize, 72] {
        let mut game = scenario(Q);
        let heroes: Vec<_> = (0..width)
            .map(|_| spawn(&mut game, Q, bear, Zone::Battlefield))
            .collect();
        let untargeted = spawn(&mut game, Q, bear, Zone::Battlefield);
        for _ in 0..3 {
            spawn(&mut game, Q, Card::HillGiant, Zone::Battlefield);
        }
        let card = spawn(&mut game, Q, Card::Divination, Zone::Hand);
        game.state.players[Q.index()].mana = [0, width as _, 0, 0, 0, 0];
        act(&mut game, Action::AnnounceCast { card });
        for (i, &hero) in heroes.iter().enumerate() {
            if i == 0 || i == width / 2 {
                Game::take_target_payment_proofs();
                Game::limit_next_legality_check(4096 * game.state.objects.len());
                let menu = game.legal_action_space();
                assert!(!menu.manual_actions);
                let proofs = Game::take_target_payment_proofs();
                assert!(proofs <= 3, "width {width}, {proofs} funding proofs");
                assert_eq!(
                    menu.choices
                        .iter()
                        .filter(|a| matches!(a, Action::ChooseTarget { .. }))
                        .count(),
                    width + 4 - i
                );
            }
            act(&mut game, choose(hero));
        }
        reject(&mut game, choose(untargeted));
        act(&mut game, Action::FinishTargets);
        pay(&mut game);
        let sources: std::collections::BTreeSet<_> = game
            .state
            .stack
            .iter()
            .chain(&game.state.pending_triggers)
            .chain(&game.state.ordering_triggers)
            .filter(|s| matches!(s.kind, StackKind::TriggeredAbility { .. }))
            .map(|s| s.source().unwrap().object.card)
            .collect();
        assert_eq!(sources, heroes.into_iter().collect());
        assert_eq!(game.state.players[Q.index()].mana, [0; 6]);
    }
}

#[test]
fn an_intermediate_strive_prefix_can_be_the_only_affordable_size() {
    let _scope =
        fixture_rules::activate(&[(Card::HillGiant, &DISCOUNT), (Card::Divination, &STRIVE)]);
    let mut game = scenario(Q);
    for _ in 0..3 {
        spawn(&mut game, Q, Card::HillGiant, Zone::Battlefield);
    }
    let card = spawn(&mut game, Q, Card::Divination, Zone::Hand);
    game.state.players[Q.index()].mana = U;
    act(&mut game, Action::AnnounceCast { card });
    reject(&mut game, Action::FinishTargets);
    let pick = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ChooseTarget { .. }))
        .unwrap();
    fork(&mut game, pick);
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::ChooseTarget { .. }))
    );
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].mana, [0; 6]);
}

const TARGETED: TriggerCondition = TriggerCondition::SelfTargeted {
    relation: CastRelation::Any,
    spells_only: false,
};
const GRANT: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::untargeted(TARGETED, &[Instruction::SacrificeSource]),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TARGETED),
            &[Instruction::SacrificeSource],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentTrigger(1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn granted_target_trigger_uses_bearer_and_survives_loss_of_attachment() {
    let enchantment = Card::from_name("Combat Research").unwrap();
    let _scope = fixture_rules::activate(&[(enchantment, &GRANT), (Card::Divination, &PAIR)]);
    for controller in [P, Q] {
        let mut game = scenario(P);
        let host = put(&mut game, controller, "Bear Cub", Zone::Battlefield);
        let aura = spawn(&mut game, P, enchantment, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(host)));
        settle(&mut game);
        let mut own = game.clone();
        let naturalize = put(&mut own, P, "Naturalize", Zone::Hand);
        cast(&mut own, naturalize, Some(Target::Card(aura)));
        assert_eq!(own.state.stack.len(), 2);
        assert_eq!(
            own.state.stack.last().unwrap().source().unwrap().object,
            own.object_ref(aura)
        );
        settle(&mut own);
        assert_eq!(own.object_view(host).zone, Zone::Battlefield);

        let mut ability = game.clone();
        let card = put(&mut ability, P, "Icy Manipulator", Zone::Battlefield);
        act(
            &mut ability,
            Action::AnnounceActivate {
                card,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(&mut ability, choose(host));
        pay(&mut ability);
        assert_eq!(ability.state.stack.last().unwrap().controller, controller);
        settle(&mut ability);
        assert_eq!(ability.object_view(host).zone, Zone::Graveyard);

        let card = spawn(&mut game, P, Card::Divination, Zone::Hand);
        announce(&mut game, card, &[Target::Card(host); 2]);
        assert_eq!(game.state.stack.len(), 2);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.source().unwrap().object, game.object_ref(host));
        assert_eq!(trigger.controller, controller);
        assert_eq!(
            trigger.attachment_trigger.as_ref().unwrap().grantor,
            game.object_ref(aura)
        );
        game.move_object(aura, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.object_view(host).zone, Zone::Graveyard);
    }
}

const EXCHANGE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesUntapped,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOURS
            })),
            TargetSpec::one(TargetRule::Grouped {
                base: &TargetRule::Object(ObjectTarget::OPPONENTS),
                constraint: TargetGroupConstraint::SharesCardTypeWithGroup(0),
            }),
        ]),
        program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
    }],
    ..CardRules::EMPTY
};
const UNTAP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::Untap(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn untap_exchange_requires_a_targetable_partner_and_both_targets_at_resolution() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE), (opt, &UNTAP)]);
    let mut game = scenario(P);
    let thief = spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    game.state.objects[thief as usize].tapped = true;
    let spell = spawn(&mut game, P, opt, Zone::Hand);
    let land = put(&mut game, Q, "Darksteel Citadel", Zone::Battlefield);
    let wrong = put(&mut game, Q, "Forest", Zone::Battlefield);
    let mut no_pair = game.clone();
    cast(&mut no_pair, spell, Some(Target::Card(thief)));
    settle(&mut no_pair);
    assert!(!no_pair.object_view(thief).tapped);

    let sword = put(&mut game, P, "Short Sword", Zone::Battlefield);
    let own_land = put(&mut game, P, "Darksteel Citadel", Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(thief)));
    pass_pair(&mut game);
    reject(&mut game, choose(thief));
    reject(&mut game, choose(own_land));
    fork(&mut game, choose(sword));
    reject(&mut game, choose(wrong));
    reject(&mut game, choose(own_land));
    fork(&mut game, choose(land));

    let mut departed = game.clone();
    departed.move_object(land, Zone::Graveyard);
    pass_pair(&mut departed);
    if departed
        .legal_actions()
        .contains(&Action::ChooseOptional { accept: true })
    {
        act(&mut departed, Action::ChooseOptional { accept: true });
    }
    settle(&mut departed);
    assert_eq!(departed.object_view(sword).controller, P);
    pass_pair(&mut game);
    for accept in [false, true] {
        let mut branch = game.clone();
        fork(&mut branch, Action::ChooseOptional { accept });
        settle(&mut branch);
        assert_eq!(
            branch.object_view(sword).controller,
            if accept { Q } else { P }
        );
        assert_eq!(
            branch.object_view(land).controller,
            if accept { P } else { Q }
        );
    }
}

#[test]
fn a_life_fee_target_can_be_the_only_way_to_afford_an_optional_strive_cast() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Permanent,
        ..DISCOUNT
    };
    let equipment = Card::from_name("Short Sword").unwrap();
    let _scope = fixture_rules::activate(&[(equipment, &PROVIDER), (Card::Divination, &STRIVE)]);
    let mut game = scenario(P);
    for _ in 0..2 {
        spawn(&mut game, P, equipment, Zone::Battlefield);
    }
    let dragon = put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield);
    let card = spawn(&mut game, P, Card::Divination, Zone::Hand);
    game.state.players[P.index()].mana = U;
    let mut short = game.clone();
    short.state.players[P.index()].life = 2;
    reject(&mut short, Action::AnnounceCast { card });
    act(&mut game, Action::AnnounceCast { card });
    reject(&mut game, Action::FinishTargets);
    fork(&mut game, choose(dragon));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    assert_eq!(game.state.pending, Pending::CastCosts { player: P });
    crate::support::choose(&mut game, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 17);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    assert!(game.object_view(dragon).tapped);
}

#[test]
fn uniform_creature_discounts_preserve_the_whole_exact_x_domain() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &DISCOUNT)]);
    let mut game = scenario(P);
    spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    let creatures = (0..170)
        .map(|_| put(&mut game, Q, "Bear Cub", Zone::Battlefield))
        .collect::<Vec<_>>();
    let card = put(&mut game, P, "Icy Blast", Zone::Hand);
    game.state.players[P.index()].mana = U;
    act(&mut game, Action::AnnounceCast { card });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 171
        }]
    );
    reject(&mut game, Action::ChooseX { value: 172 });
    let mut raw = game.clone();
    act(&mut raw, Action::ChooseX { value: 80 });
    fork(&mut game, Action::ChooseX { value: 85 });
    for &target in &creatures[..85] {
        act(&mut game, choose(target));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
    pay(&mut game);
    assert_eq!(game.state.stack[0].x, Some(85));
    assert_eq!(game.state.stack[0].targets.len(), 85);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].mana, [0; 6]);
    for (i, id) in creatures.iter().enumerate() {
        assert_eq!(game.object_view(*id).tapped, i < 85);
    }
}

#[test]
fn strive_shares_a_bundle_tax_and_reserves_life_before_ranking_mana_savings() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledInstantSorceryReductionPerTargetCreature(4),
                StaticAbilityFragment::NoncreatureSpellTax(2),
            ],
        }],
        ..CardRules::EMPTY
    };
    let equipment = Card::from_name("Short Sword").unwrap();
    let _scope = fixture_rules::activate(&[(equipment, &PROVIDER), (Card::Divination, &STRIVE)]);
    let mut game = scenario(P);
    spawn(&mut game, P, equipment, Zone::Battlefield);
    let tax = put(&mut game, Q, "Kasmina, Enigmatic Mentor", Zone::Battlefield);
    game.add_counter(tax, CounterKind::Loyalty, 5);
    let crab = put(&mut game, Q, "Charix, the Raging Isle", Zone::Battlefield);
    let dragons = (0..12)
        .map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield))
        .collect::<Vec<_>>();
    let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let card = spawn(&mut game, P, Card::Divination, Zone::Hand);
    game.state.players[P.index()].mana = [0, 2, 0, 0, 0, 0];
    game.state.players[P.index()].life = 4;
    // One creature costs {2}{U} (two base + two fixed + two shared - four).
    // A second reduces the remaining generic to zero and adds the other {U}.
    // Only a Bear and a Dragon fit without a second life fee or Charix's tax.
    let mut short = game.clone();
    short.state.players[P.index()].life = 2;
    reject(&mut short, Action::AnnounceCast { card });
    act(&mut game, Action::AnnounceCast { card });
    Game::take_target_payment_proofs();
    let menu = game.legal_action_space();
    let proofs = Game::take_target_payment_proofs();
    assert!(!menu.manual_actions);
    assert!(proofs <= 4, "{proofs} proofs for three classes and finish");
    assert!(!menu.choices.contains(&choose(crab)));
    assert!(menu.choices.contains(&choose(bear)));
    assert!(dragons.iter().all(|&id| menu.choices.contains(&choose(id))));
    reject(&mut game, choose(crab));
    for [first, second] in [[dragons[0], bear], [bear, dragons[0]]] {
        let mut branch = game.clone();
        fork(&mut branch, choose(first));
        reject(&mut branch, Action::FinishTargets);
        if first != bear {
            reject(&mut branch, choose(dragons[1]));
        }
        fork(&mut branch, choose(second));
        act(&mut branch, Action::FinishTargets);
        pay(&mut branch);
        crate::support::choose(&mut branch, |a| matches!(a, Action::ChooseCastCost { .. }));
        settle(&mut branch);
        assert_eq!(branch.state.players[P.index()].life, 1);
        assert_eq!(branch.state.players[P.index()].mana, [0; 6]);
        assert!(branch.object_view(first).tapped && branch.object_view(second).tapped);
    }
}

#[test]
fn mixed_target_prices_keep_interior_x_and_stop_at_the_last_affordable_creature() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &DISCOUNT)]);
    let mut board = scenario(P);
    spawn(&mut board, P, Card::HillGiant, Zone::Battlefield);
    let bears = (0..170)
        .map(|_| put(&mut board, Q, "Bear Cub", Zone::Battlefield))
        .collect::<Vec<_>>();
    let card = put(&mut board, P, "Icy Blast", Zone::Hand);
    board.state.players[P.index()].mana = U;
    for (target, life, killian, maximum) in [
        ("Terror of the Peaks", 20, false, 172),
        ("Terror of the Peaks", 2, false, 171),
        ("Charix, the Raging Isle", 20, true, 173),
        ("Charix, the Raging Isle", 20, false, 171),
    ] {
        let mut game = board.clone();
        game.state.players[P.index()].life = life;
        if killian {
            put(&mut game, P, "Killian, Ink Duelist", Zone::Battlefield);
        }
        let extra = put(&mut game, Q, target, Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card });
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 0,
                maximum
            }],
            "{target} at {life} life, Killian {killian}"
        );
        reject(&mut game, Action::ChooseX { value: maximum + 1 });
        let mut branch = game.clone();
        fork(&mut branch, Action::ChooseX { value: maximum / 2 });
        act(&mut game, Action::ChooseX { value: 85 });
        if maximum == 171 {
            reject(&mut game, choose(extra));
        }
        for &bear in &bears[..85] {
            act(&mut game, choose(bear));
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
        pay(&mut game);
        assert_eq!(game.state.stack[0].x, Some(85));
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, life);
        assert!(!game.object_view(extra).tapped);
        assert!(bears[..85].iter().all(|&id| game.object_view(id).tapped));
    }
}

#[test]
fn exact_x_can_be_affordable_only_in_the_middle_of_a_large_mixed_board() {
    const TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NoncreatureSpellTax(40)],
        }],
        ..CardRules::EMPTY
    };
    let sword = Card::from_name("Short Sword").unwrap();
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &DISCOUNT), (sword, &TAX)]);
    let mut game = scenario(P);
    spawn(&mut game, P, Card::HillGiant, Zone::Battlefield);
    spawn(&mut game, Q, sword, Zone::Battlefield);
    // Each Witch saves one additional mana after offsetting the X symbol.
    // The Giant breaks even. At most 20 Elementals fit the remaining savings.
    for _ in 0..80 {
        put(&mut game, Q, "Accursed Witch", Zone::Battlefield);
    }
    for _ in 0..90 {
        put(&mut game, Q, "Boreal Elemental", Zone::Battlefield);
    }
    let card = put(&mut game, P, "Icy Blast", Zone::Hand);
    game.state.players[P.index()].mana = U;
    act(&mut game, Action::AnnounceCast { card });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 40,
            maximum: 101
        }]
    );
    reject(&mut game, Action::ChooseX { value: 39 });
    reject(&mut game, Action::ChooseX { value: 102 });
    fork(&mut game, Action::ChooseX { value: 70 });
}

#[test]
fn copied_strive_dispatches_granted_targets_in_one_metered_attachment_batch() {
    let aura = Card::from_name("Combat Research").unwrap();
    let _scope = fixture_rules::activate(&[(aura, &GRANT), (Card::Divination, &STRIVE)]);
    for width in [40, 171] {
        for stacked in [false, true] {
            let mut game = scenario(P);
            let card = spawn(&mut game, P, Card::Divination, Zone::Hand);
            announce(&mut game, card, &[]);
            let mut copy = game.allocate_spell_copy(&game.state.stack[0].clone(), P);
            // Force the layer-six evaluation even on a sparse board. On the
            // stacked host it leaves one distinct surviving slot per giver.
            put(
                &mut game,
                P,
                "Callaphe, Beloved of the Sea",
                Zone::Battlefield,
            );
            let mut expected = Vec::new();
            let mut recipient = None;
            for i in 0..width {
                if i == 0 || !stacked {
                    let host = put(&mut game, P, "Bear Cub", Zone::Battlefield);
                    recipient = Some(game.object_ref(host));
                    copy.targets.push(game.bind_target(Target::Card(host)));
                }
                let giver = spawn(&mut game, Q, aura, Zone::Battlefield);
                game.state.objects[giver as usize].attached_to = recipient;
                expected.push((recipient.unwrap(), game.object_ref(giver)));
            }
            let mut branch = game.clone();
            let before = ability_evaluation::EVALUATION_COUNT.get();
            // A distinct host includes its own frozen object and evaluated
            // layer slots. A stacked grant needs just the provider and packet.
            // At 171 hosts a repeated arena walk alone adds 342 units per host.
            let per_grant = if stacked { 640 } else { 900 };
            Game::limit_next_legality_check(per_grant * width);
            game.check_work(|| branch.push_targeted_stack_copy(copy))
                .unwrap_or_else(|| {
                    panic!("repeated attachment reads at {width}, stacked {stacked}")
                });
            assert_eq!(ability_evaluation::EVALUATION_COUNT.get() - before, 1);
            assert_eq!(branch.state.pending_triggers.len(), width);
            for (packet, (host, giver)) in branch.state.pending_triggers.iter().zip(expected) {
                assert_eq!(packet.source().unwrap().object, host);
                assert_eq!(packet.controller, P);
                assert_eq!(
                    branch.state.objects[host.card as usize]
                        .turn_history
                        .targeted_by(),
                    1 << P.index()
                );
                assert_eq!(
                    branch.state.objects[giver.card as usize]
                        .turn_history
                        .targeted_by(),
                    0
                );
                assert_eq!(
                    game.state.objects[host.card as usize]
                        .turn_history
                        .targeted_by(),
                    0
                );
                let event = packet.attachment_trigger.as_ref().unwrap();
                assert_eq!((event.recipient, event.grantor), (host, giver));
                let origin = event.static_origin.unwrap();
                assert_eq!((origin.provider, origin.ability), (giver, 1));
                assert_eq!((origin.line, origin.fragment), (1, 0));
            }
        }
    }
}

const CONFLUENCE: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            life: 1,
            ..ActivationCost::TAP
        },
        &[Instruction::AddMana(ManaProduction::Choice {
            mask: 31,
            amount: 1,
        })],
    )],
    ..CardRules::EMPTY
};

#[test]
fn exact_x_can_reserve_life_for_mana_instead_of_a_cheaper_tempting_target() {
    let land = Card::from_name("Multiversal Passage").unwrap();
    let _scope = fixture_rules::activate(&[(land, &CONFLUENCE)]);
    for x in [1u32, 2] {
        let mut game = scenario(P);
        for _ in 0..x + 2 {
            spawn(&mut game, P, land, Zone::Battlefield);
        }
        let crab = put(&mut game, Q, "Charix, the Raging Isle", Zone::Battlefield);
        let dragon = put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield);
        let bear = (x == 2).then(|| put(&mut game, Q, "Bear Cub", Zone::Battlefield));
        let card = put(&mut game, P, "Icy Blast", Zone::Hand);
        game.state.players[P.index()].life = i128::from(x + 2);
        game.state.players[P.index()].mana = U;
        act(&mut game, Action::AnnounceCast { card });
        // Paying the extra two mana for Charix saves the three life needed
        // by Terror. Every generic mana here needs exactly one life.
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 0,
                maximum: x
            }]
        );
        fork(&mut game, Action::ChooseX { value: x });
        reject(&mut game, choose(dragon));
        if let Some(bear) = bear {
            act(&mut game, choose(bear));
        }
        act(&mut game, choose(crab));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let attempt = game.observe(P).attempt.unwrap();
        assert_eq!(attempt.locked_cost.unwrap().generic, x + 2);
    }

    // Neither two Dragons (eight life in total) nor two Elementals (six
    // mana-producing lands) fit. One of each needs four lands and seven life.
    let mut game = scenario(P);
    for _ in 0..4 {
        spawn(&mut game, P, land, Zone::Battlefield);
    }
    let elementals = [(); 2].map(|_| put(&mut game, Q, "Boreal Elemental", Zone::Battlefield));
    let dragons = [(); 2].map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield));
    let card = put(&mut game, P, "Icy Blast", Zone::Hand);
    game.state.players[P.index()].life = 7;
    game.state.players[P.index()].mana = U;
    act(&mut game, Action::AnnounceCast { card });
    fork(&mut game, Action::ChooseX { value: 2 });
    for [first, invalid, valid] in [
        [dragons[0], dragons[1], elementals[0]],
        [elementals[0], elementals[1], dragons[0]],
    ] {
        let mut branch = game.clone();
        fork(&mut branch, choose(first));
        reject(&mut branch, choose(invalid));
        act(&mut branch, choose(valid));
        if branch.legal_actions().contains(&Action::FinishTargets) {
            act(&mut branch, Action::FinishTargets);
        }
        assert_eq!(
            branch
                .observe(P)
                .attempt
                .unwrap()
                .locked_cost
                .unwrap()
                .generic,
            4
        );
    }
}

#[test]
fn exact_x_can_be_payable_only_after_reserving_life_for_the_colored_symbol() {
    const TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::NoncreatureSpellTax(4)],
        }],
        ..CardRules::EMPTY
    };
    let sword = Card::from_name("Short Sword").unwrap();
    let land = Card::from_name("Multiversal Passage").unwrap();
    let _scope = fixture_rules::activate(&[
        (Card::HillGiant, &DISCOUNT),
        (sword, &TAX),
        (land, &CONFLUENCE),
    ]);
    let mut game = scenario(P);
    let giants = [(); 2].map(|_| spawn(&mut game, P, Card::HillGiant, Zone::Battlefield));
    spawn(&mut game, Q, sword, Zone::Battlefield);
    let dragons = [(); 3].map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield));
    let source = spawn(&mut game, P, land, Zone::Battlefield);
    let card = put(&mut game, P, "Icy Blast", Zone::Hand);
    game.state.players[P.index()].mana = [0; 6];
    game.state.players[P.index()].life = 9;

    // Three targets leave a generic mana unpaid. Five require ten life,
    // including the life to produce the blue mana. Only four can work.
    act(&mut game, Action::AnnounceCast { card });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 4,
            maximum: 4
        }]
    );
    reject(&mut game, Action::ChooseX { value: 3 });
    reject(&mut game, Action::ChooseX { value: 5 });
    fork(&mut game, Action::ChooseX { value: 4 });
    act(&mut game, choose(dragons[0]));
    act(&mut game, choose(dragons[1]));
    reject(&mut game, choose(dragons[2]));
    for giant in giants {
        act(&mut game, choose(giant));
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let locked = game.observe(P).attempt.unwrap().locked_cost.unwrap();
    assert_eq!((locked.generic, locked.colored), (0, U));
    crate::support::choose(&mut game, |a| {
        matches!(a, Action::ActivateMana { card, production, .. }
            if *card == source && *production == U)
    });
    assert_eq!(game.state.players[P.index()].life, 8);
    pay(&mut game);
    for _ in 0..2 {
        crate::support::choose(&mut game, |a| matches!(a, Action::ChooseCastCost { .. }));
    }
    assert_eq!(game.state.stack[0].x, Some(4));
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 2);
    assert!(game.object_view(dragons[0]).tapped);
    assert!(!game.object_view(dragons[2]).tapped);
}

#[test]
fn strive_can_mix_one_life_fee_with_an_extra_mana_fee() {
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledInstantSorceryReductionPerTargetCreature(6),
                StaticAbilityFragment::NoncreatureSpellTax(9),
            ],
        }],
        ..CardRules::EMPTY
    };
    const CONTROL: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::ControlledInstantSorceryReductionPerTargetCreature(5),
                StaticAbilityFragment::NoncreatureSpellTax(7),
            ],
        }],
        ..PROVIDER
    };
    let sword = Card::from_name("Short Sword").unwrap();
    let land = Card::from_name("Multiversal Passage").unwrap();
    for (rules, singleton) in [(&PROVIDER, false), (&CONTROL, true)] {
        let _scope = fixture_rules::activate(&[
            (sword, rules),
            (land, &CONFLUENCE),
            (Card::Divination, &STRIVE),
        ]);
        let mut game = scenario(P);
        spawn(&mut game, P, sword, Zone::Battlefield);
        for _ in 0..3 {
            spawn(&mut game, P, land, Zone::Battlefield);
        }
        let dragons = [(); 2].map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield));
        let elemental = put(&mut game, Q, "Boreal Elemental", Zone::Battlefield);
        put(&mut game, Q, "Boreal Elemental", Zone::Battlefield);
        let card = spawn(&mut game, P, Card::Divination, Zone::Hand);
        let blue = [0, 2, 0, 0, 0, 0];
        game.state.players[P.index()].mana = blue;
        game.state.players[P.index()].life = 6;
        // A lone Dragon costs {5}{U}, except in the control where a spare
        // blue mana can help pay {4}{U}. In both cases two Dragons need
        // seven life, two Elementals need five lands and one of each fits.
        act(&mut game, Action::AnnounceCast { card });
        reject(&mut game, Action::FinishTargets);
        for [first, second] in [[dragons[0], elemental], [elemental, dragons[0]]] {
            let mut branch = game.clone();
            fork(&mut branch, choose(first));
            assert_eq!(
                branch.legal_actions().contains(&Action::FinishTargets),
                singleton && first == dragons[0],
            );
            if first == dragons[0] {
                reject(&mut branch, choose(dragons[1]));
            }
            fork(&mut branch, choose(second));
            act(&mut branch, Action::FinishTargets);
            let locked = branch.observe(P).attempt.unwrap().locked_cost.unwrap();
            assert_eq!((locked.generic, locked.colored), (3, blue));
        }
    }
}

#[test]
fn exact_x_can_trade_life_fees_for_expensive_mana_sources() {
    let land = Card::from_name("Multiversal Passage").unwrap();
    let _scope = fixture_rules::activate(&[(land, &CONFLUENCE)]);
    let mut game = scenario(P);
    for _ in 0..5 {
        spawn(&mut game, P, land, Zone::Battlefield);
    }
    for _ in 0..3 {
        put(&mut game, P, "Staff of Compleation", Zone::Battlefield);
    }
    let dragons = [(); 3].map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield));
    let whales = [(); 2].map(|_| put(&mut game, Q, "Pursued Whale", Zone::Battlefield));
    let elemental = put(&mut game, Q, "Boreal Elemental", Zone::Battlefield);
    let card = put(&mut game, P, "Icy Blast", Zone::Hand);
    game.state.players[P.index()].life = 11;
    game.state.players[P.index()].mana = U;

    // At X=3 one Dragon and the two cheapest other creatures need eight
    // generic mana. The lands and Staffs can produce it only by paying all
    // eleven life. A second Dragon saves the six life spent on the Staffs.
    // A third saves just two life in mana while adding a three-life fee.
    act(&mut game, Action::AnnounceCast { card });
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 3
        }]
    );
    reject(&mut game, Action::ChooseX { value: 4 });
    fork(&mut game, Action::ChooseX { value: 3 });
    for whale in whales {
        reject(&mut game, choose(whale));
    }
    fork(&mut game, choose(dragons[0]));
    act(&mut game, choose(dragons[1]));
    reject(&mut game, choose(dragons[2]));
    act(&mut game, choose(elemental));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let locked = game.observe(P).attempt.unwrap().locked_cost.unwrap();
    assert_eq!((locked.generic, locked.colored), (5, U));
}

#[test]
fn exact_x_can_find_a_mixed_life_minimum_on_either_side_of_the_midpoint() {
    let land = Card::from_name("Multiversal Passage").unwrap();
    let _scope = fixture_rules::activate(&[(land, &CONFLUENCE)]);
    // Up to the desired quota, a Dragon replaces a Whale and saves three
    // Staff activations. Beyond it, each replaces an Elemental and saves
    // just two lands. Only the minimum point can pay five targets.
    for quota in [4usize, 1] {
        let mut game = scenario(P);
        let lands = 5 + 2 * (5 - quota);
        for _ in 0..lands {
            spawn(&mut game, P, land, Zone::Battlefield);
        }
        for _ in 0..6 {
            put(&mut game, P, "Staff of Compleation", Zone::Battlefield);
        }
        let dragons = [(); 5].map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield));
        for _ in 0..quota {
            put(&mut game, Q, "Pursued Whale", Zone::Battlefield);
        }
        let elementals = (quota..5)
            .map(|_| put(&mut game, Q, "Boreal Elemental", Zone::Battlefield))
            .collect::<Vec<_>>();
        let card = put(&mut game, P, "Icy Blast", Zone::Hand);
        game.state.players[P.index()].life = (lands + 3 * quota) as i128;
        game.state.players[P.index()].mana = U;
        act(&mut game, Action::AnnounceCast { card });
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 0,
                maximum: 5
            }],
            "quota {quota}"
        );
        act(&mut game, Action::ChooseX { value: 5 });
        for &dragon in &dragons[..quota] {
            act(&mut game, choose(dragon));
        }
        reject(&mut game, choose(dragons[quota]));
        for elemental in elementals {
            act(&mut game, choose(elemental));
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let locked = game.observe(P).attempt.unwrap().locked_cost.unwrap();
        assert_eq!((locked.generic, locked.colored), (lands as u32, U));
    }
}

#[test]
fn many_target_life_fees_are_affordable_together_but_paid_separately() {
    for (width, with_angel, spare) in [
        (17u32, false, 1),
        (17, true, 1),
        (17, true, 0),
        (40, false, 1),
        (171, false, 1),
    ] {
        let mut game = scenario(P);
        // With exactly enough life, the Angel replaces only the final fee.
        let angel = with_angel.then(|| put(&mut game, P, "Enduring Angel", Zone::Battlefield));
        let x = width + u32::from(with_angel);
        let dragons = (0..width)
            .map(|_| put(&mut game, Q, "Terror of the Peaks", Zone::Battlefield))
            .collect::<Vec<_>>();
        let card = put(&mut game, P, "Icy Blast", Zone::Hand);
        game.state.players[P.index()].mana = [0, 1, 0, 0, 0, x];
        let fees = 3 * i128::from(width);
        game.state.players[P.index()].life = fees + spare;
        let mut short = game.clone();
        short.state.players[P.index()].life = fees - 1;

        act(&mut game, Action::AnnounceCast { card });
        assert_eq!(
            game.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 0,
                maximum: x
            }],
        );
        act(&mut short, Action::AnnounceCast { card });
        assert_eq!(
            short.x_choice().unwrap().intervals,
            vec![XInterval {
                minimum: 0,
                maximum: x - 1
            }],
        );
        reject(&mut short, Action::ChooseX { value: x });
        if width == 17 && !with_angel {
            let mut prohibited = scenario(P);
            put(&mut prohibited, Q, "Karn's Sylex", Zone::Battlefield);
            for _ in 0..width {
                put(&mut prohibited, Q, "Terror of the Peaks", Zone::Battlefield);
            }
            let card = put(&mut prohibited, P, "Icy Blast", Zone::Hand);
            prohibited.state.players[P.index()].mana = game.state.players[P.index()].mana;
            prohibited.state.players[P.index()].life = fees + 1;
            act(&mut prohibited, Action::AnnounceCast { card });
            assert_eq!(
                prohibited.x_choice().unwrap().intervals,
                vec![XInterval {
                    minimum: 0,
                    maximum: 0
                }]
            );
            reject(&mut prohibited, Action::ChooseX { value: 1 });
        }

        fork(&mut game, Action::ChooseX { value: x });
        if let Some(angel) = angel {
            act(&mut game, choose(angel));
        }
        for &dragon in &dragons {
            act(&mut game, choose(dragon));
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        assert_eq!(game.state.players[P.index()].life, fees + spare);
        assert_eq!(game.state.players[P.index()].mana, [0; 6]);
        Game::limit_next_legality_check(1024 + 512 * width as usize);
        let menu = game.legal_action_space();
        assert!(!menu.manual_actions);
        let clauses = menu
            .choices
            .iter()
            .filter_map(|action| match action {
                Action::ChooseCastCost { clause } => Some(*clause),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(clauses, (1..=width as u16).collect::<Vec<_>>());
        // Each original slot remains addressable. Paying the last one first
        // leaves every earlier payment in its original place.
        for clause in clauses.into_iter().rev() {
            let action = Action::ChooseCastCost { clause };
            if u32::from(clause) == width {
                fork(&mut game, action.clone());
                reject(&mut game, action);
            } else {
                act(&mut game, action);
            }
            let remaining = spare + 3 * i128::from(clause - 1);
            assert_eq!(
                game.state.players[P.index()].life,
                if remaining == 0 { 3 } else { remaining }
            );
            if let Some(angel) = angel {
                assert_eq!(game.is_transformed(angel), remaining == 0);
            }
        }
        assert_eq!(game.state.stack[0].targets.len(), x as usize);
        settle(&mut game);
        if let Some(angel) = angel {
            let view = game.object_view(angel);
            assert_eq!(game.is_transformed(angel), spare == 0);
            assert!(view.tapped);
        }
        assert!(dragons.iter().all(|&id| game.object_view(id).tapped));
    }
}

#[test]
fn opposing_strive_dispatches_only_real_ward_grants_in_provider_order() {
    const WARD: TriggeredAbility = TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Related,
        )],
    );
    const TEMPORARY: CardRules = CardRules {
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
                &[Instruction::gain_life(1)],
            ),
            WARD,
        ],
        ..STRIVE
    };
    const STATIC: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[WARD],
        static_groups: &[StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ControlledCreatureTrigger {
                ability: 0,
                other: true,
                nontoken: false,
            }],
        }],
        ..CardRules::EMPTY
    };
    let aura = Card::from_name("Combat Research").unwrap();
    let _scope = fixture_rules::activate(&[
        (aura, &GRANT),
        (Card::Divination, &TEMPORARY),
        (Card::GrizzlyBears, &STATIC),
    ]);
    for width in [40, 171] {
        for ward in [false, true] {
            let mut game = scenario(P);
            let spell = spawn(&mut game, P, Card::Divination, Zone::Hand);
            announce(&mut game, spell, &[]);
            let original = game.state.stack[0].clone();
            let mut copy = game.allocate_spell_copy(&original, P);
            let related = StackLink {
                id: copy.id,
                controller: P,
            };
            // Evaluate layer six even without a Ward provider.
            put(
                &mut game,
                P,
                "Callaphe, Beloved of the Sea",
                Zone::Battlefield,
            );
            let provider = ward.then(|| put(&mut game, Q, "Grizzly Bears", Zone::Battlefield));
            let mut hosts = Vec::new();
            let mut expected = Vec::new();
            for _ in 0..width {
                let host = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
                hosts.push(host);
                let recipient = game.object_ref(host);
                copy.targets.push(game.bind_target(Target::Card(host)));
                let giver = spawn(&mut game, P, aura, Zone::Battlefield);
                game.state.objects[giver as usize].attached_to = Some(recipient);
                expected.push((recipient, game.object_ref(giver), None));
                if let Some(provider) = provider {
                    let armor = put(&mut game, Q, "Leather Armor", Zone::Battlefield);
                    game.state.objects[armor as usize].attached_to = Some(recipient);
                    for id in [spell, provider, armor] {
                        expected.push((recipient, game.object_ref(id), Some(related)));
                    }
                }
            }
            // A Launch the Fleet style grant must never create a Ward packet.
            game.grant_temporary_ability_to(&original, 0, &hosts);
            if ward {
                game.grant_temporary_ability_to(&original, 1, &hosts);
            }
            let mut branch = game.clone();
            let before = ability_evaluation::EVALUATION_COUNT.get();
            Game::limit_next_legality_check((if ward { 1750 } else { 920 }) * width);
            game.check_work(|| branch.push_targeted_stack_copy(copy))
                .unwrap_or_else(|| panic!("repeated Ward reads at width {width}, ward {ward}"));
            assert_eq!(ability_evaluation::EVALUATION_COUNT.get() - before, 1);
            assert_eq!(branch.state.pending_triggers.len(), expected.len());
            for (packet, (host, giver, link)) in branch.state.pending_triggers.iter().zip(expected)
            {
                assert_eq!(packet.source().unwrap().object, host);
                assert_eq!(packet.controller, Q);
                let event = packet.attachment_trigger.as_ref().unwrap();
                assert_eq!((event.recipient, event.grantor), (host, giver));
                assert_eq!(packet.related_stack, link);
            }
        }
    }
}

#[test]
fn opposing_targets_share_ward_filters_and_check_self_ward_only_on_its_source() {
    const SELF_WARD: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::SourceConditionalWard {
                condition: StatValue::SourceUntapped,
                ability: 0,
            }],
        }],
        triggers: &[TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::Ward),
            &[Instruction::counter_unless_pay::<1>(
                CounterSubject::Related,
            )],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SELF_WARD),
        (Card::Divination, &STRIVE),
    ]);
    for (providers, targets) in [(40, 40), (40, 171), (171, 40), (171, 171)] {
        let mut game = scenario(P);
        let spell = spawn(&mut game, P, Card::Divination, Zone::Hand);
        announce(&mut game, spell, &[]);
        let mut copy = game.allocate_spell_copy(&game.state.stack[0].clone(), P);
        let mut expected = Vec::new();
        let mut legend = None;
        for i in 0..providers {
            put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
            put(&mut game, Q, "Long River Lurker", Zone::Battlefield);
            if i == providers / 2 {
                let dragon = put(&mut game, Q, "Iymrith, Desert Doom", Zone::Battlefield);
                legend = Some(dragon);
                expected.push(game.object_ref(dragon));
            }
            let bird = put(&mut game, Q, "Gold-Forged Thopteryx", Zone::Battlefield);
            expected.push(game.object_ref(bird));
        }
        for _ in 0..targets {
            let bear = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
            copy.targets.push(game.bind_target(Target::Card(bear)));
        }
        // The ordinary targets match no providers. The Dragon qualifies for
        // all legendary grants, interleaved with its own conditional Ward.
        let dragon = legend.unwrap();
        copy.targets.push(game.bind_target(Target::Card(dragon)));
        let mut branch = game.clone();
        Game::limit_next_legality_check(192 * (providers + targets));
        game.check_work(|| branch.push_targeted_stack_copy(copy))
            .unwrap_or_else(|| {
                panic!("repeated scans of {providers} Ward groups for {targets} targets")
            });
        assert_eq!(branch.state.pending_triggers.len(), expected.len());
        for (packet, giver) in branch.state.pending_triggers.iter().zip(expected) {
            assert_eq!(packet.source().unwrap().object, game.object_ref(dragon));
            assert_eq!(packet.attachment_trigger.as_ref().unwrap().grantor, giver);
        }
    }
}
