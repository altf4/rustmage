//! D20 tables coupled to paid plays, simultaneous sacrifice, damage, and attachment.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

const ROLL: Instruction = Instruction::RollDice(DiceRollSpec::D20);
const fn band(minimum: i64, maximum: i64) -> Instruction {
    Instruction::IfDieResult {
        minimum,
        maximum,
        skip: 1,
    }
}
const fn impulse(amount: u16) -> Instruction {
    Instruction::ExileTopPlay {
        amount,
        next_turn: false,
    }
}
const CHANNELER: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            ROLL,
            band(1, 9),
            impulse(1),
            band(10, 19),
            impulse(2),
            band(20, 20),
            impulse(3),
        ],
    }],
    ..CardRules::EMPTY
};
const ANY_PERMANENT: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    other: false,
    nonland: false,
    source_only: false,
    kinds: 0,
    tokens: None,
    subtype: None,
    artifact_enchantment_or_token: false,
};
const fn sacrifice(players: PlayerSet, amount: u16) -> Instruction {
    Instruction::ChooseObjects {
        kind: EffectChoiceKind::Sacrifice,
        players,
        filter: ANY_PERMANENT,
        amount,
        optional_skip: None,
    }
}
const ELEMENTAL: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            ROLL,
            band(1, 9),
            sacrifice(PlayerSet::Each, 1),
            band(10, 19),
            sacrifice(PlayerSet::Opponent, 1),
            band(20, 20),
            sacrifice(PlayerSet::Opponent, 2),
        ],
    }],
    ..CardRules::EMPTY
};
const FIREBALL: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1 | 64,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::Damage(5),
            ROLL,
            band(1, 9),
            Instruction::DamagePlayers(PlayerSet::Each, 2),
            band(10, 20),
            Instruction::DamagePlayers(PlayerSet::Opponent, 2),
        ],
    ),
    ..CardRules::EMPTY
};
const SHIELD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventControlledCreatureDamageThisTurn],
    ),
    ..CardRules::EMPTY
};
const GOBLIN: Card = Card::from_catalogue_id(5324);
const MORNINGSTAR: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            ROLL,
            band(1, 9),
            Instruction::CreateTokens {
                token: GOBLIN,
                amount: 1,
                tapped: false,
            },
            band(10, 20),
            Instruction::JobSelect { token: GOBLIN },
        ],
    }],
    ..CardRules::EMPTY
};
fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn branch(g: &mut Game, action: Action) {
    let old = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut indexed = g.clone();
    indexed
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&old).unwrap();
    act(&mut indexed, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
}
fn resolve_roll(g: &mut Game, seed: u64) {
    g.state.rng = Rng(seed);
    act(g, Action::Pass);
    branch(g, Action::Pass);
}
#[test]
fn attacker_roll_grants_independent_paid_plays_for_the_exact_number_of_top_cards() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &CHANNELER)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        for (seed, count) in [(7, 1usize), (4, 2), (17, 3)] {
            let mut g = scenario(player);
            let attacker = put(&mut g, player, "Hill Giant", Zone::Battlefield);
            let second = put(&mut g, player, "Shock", Zone::Library);
            let first = put(&mut g, player, "Shock", Zone::Library);
            let land = put(&mut g, player, "Forest", Zone::Library);
            g.state.step = Step::Attackers;
            g.state.pending = Pending::Attackers;
            act(&mut g, Action::Attack { card: attacker });
            act(&mut g, Action::FinishAttackers);
            g.move_object(attacker, Zone::Exile);
            resolve_roll(&mut g, seed);
            let rows = g.observe(other).exile_permissions;
            assert_eq!(rows.len(), count);
            for id in [land, first, second].into_iter().take(count) {
                assert!(rows.iter().any(|row| row.object == g.object_ref(id)
                    && row.player == player
                    && row.expiry == ExilePlayExpiry::Turn(g.state.turn)));
            }
            reject(&mut g, Action::PlayLand { card: land });
            g.state.step = Step::Main2;
            let mut expired = g.clone();
            expired.state.step = Step::Cleanup;
            expired.finish_cleanup();
            assert!(expired.observe(player).exile_permissions.is_empty());
            branch(&mut g, Action::PlayLand { card: land });
            assert_eq!(g.object_view(land).zone, Zone::Battlefield);
            for card in [first, second].into_iter().take(count - 1) {
                g.state.players[player.index()].mana = [0; 6];
                reject(&mut g, Action::AnnounceExile { card });
                g.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
                act(&mut g, Action::AnnounceExile { card });
                act(
                    &mut g,
                    Action::ChooseTarget {
                        target: Target::Player(other),
                    },
                );
                pay(&mut g);
                settle(&mut g);
                assert_eq!(g.state.players[player.index()].mana, [0; 6]);
                assert_eq!(g.object_view(card).zone, Zone::Graveyard);
            }
            assert_eq!(
                g.state.players[other.index()].life,
                20 - 2 * (count as i128 - 1)
            );
        }
    }
}

#[test]
fn sacrifice_bands_choose_in_turn_order_then_move_all_selected_permanents_together() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ELEMENTAL)]);
    for (seed, each, amount) in [(7, true, 1), (4, false, 1), (17, false, 2)] {
        let p = Player::P1;
        let mut g = scenario(p);
        let own = put(&mut g, p, "Forest", Zone::Battlefield);
        let first = put(&mut g, p.other(), "Forest", Zone::Battlefield);
        let second = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let survivor = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
        let source = put(&mut g, p, "Hill Giant", Zone::Hand);
        cast(&mut g, source, None);
        passes(&mut g);
        resolve_roll(&mut g, seed);
        if each {
            assert_eq!(g.actor(), Some(p));
            let object = g.object_ref(own);
            branch(&mut g, Action::Sacrifice { object });
            assert!(g.on_battlefield(own));
        }
        assert_eq!(g.actor(), Some(p.other()));
        let wrong = g.object_ref(own);
        reject(&mut g, Action::Sacrifice { object: wrong });
        reject(&mut g, Action::DeclineEffectPayment);
        let object = g.object_ref(first);
        branch(&mut g, Action::Sacrifice { object });
        if amount == 2 {
            assert!(g.on_battlefield(first));
            reject(&mut g, Action::Sacrifice { object });
            let second = g.object_ref(second);
            branch(&mut g, Action::Sacrifice { object: second });
        }
        assert_eq!(
            g.object_view(own).zone,
            if each {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(g.object_view(first).zone, Zone::Graveyard);
        assert_eq!(
            g.object_view(second).zone,
            if amount == 2 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert!(g.on_battlefield(survivor) && g.on_battlefield(source));
    }
}

#[test]
fn fireball_roll_needs_a_legal_target_even_when_damage_to_that_target_is_prevented() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Shock, &FIREBALL), (opt, &SHIELD)]);
    for (seed, hit_owner) in [(7, true), (4, false)] {
        let p = Player::P1;
        let mut g = scenario(p);
        let shield = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, shield, None);
        settle(&mut g);
        let target = put(&mut g, p, "Gigantosaurus", Zone::Battlefield);
        let fire = put(&mut g, p, "Shock", Zone::Hand);
        let mut walker = g.clone();
        let planeswalker = put(
            &mut walker,
            p.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        walker.set_counters(planeswalker, Counters::of(CounterKind::Loyalty, 7));
        cast(&mut walker, fire, Some(Target::Card(planeswalker)));
        resolve_roll(&mut walker, seed);
        assert_eq!(walker.counter_count(planeswalker, CounterKind::Loyalty), 2);
        cast(&mut g, fire, Some(Target::Card(target)));
        let mut invalid = g.clone();
        invalid.move_object(target, Zone::Hand);
        invalid.move_object(target, Zone::Battlefield);
        passes(&mut invalid);
        assert!(invalid.observe(p).last_dice_roll.is_none());
        assert_eq!(invalid.state.players[p.other().index()].life, 20);
        resolve_roll(&mut g, seed);
        assert_eq!(g.object_view(target).damage, 0);
        assert_eq!(
            g.state.players[p.index()].life,
            if hit_owner { 18 } else { 20 }
        );
        assert_eq!(g.state.players[p.other().index()].life, 18);
    }
}

#[test]
fn equipment_roll_creates_doubled_goblins_and_only_the_high_result_attaches() {
    let bow = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(bow, &MORNINGSTAR)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let equipment = put(&mut g, p, "Short Bow", Zone::Hand);
    cast(&mut g, equipment, None);
    passes(&mut g);
    let mut low = g.clone();
    resolve_roll(&mut low, 7);
    assert_eq!(low.object_view(equipment).attached_to, None);
    assert_eq!(
        low.observe(p)
            .objects
            .iter()
            .filter(|v| v.zone == Zone::Battlefield && v.card == GOBLIN)
            .count(),
        2
    );
    let mut absent = g.clone();
    absent.move_object(equipment, Zone::Graveyard);
    resolve_roll(&mut absent, 17);
    assert_eq!(
        absent
            .observe(p)
            .objects
            .iter()
            .filter(|v| v.zone == Zone::Battlefield && v.card == GOBLIN)
            .count(),
        2
    );
    resolve_roll(&mut g, 4);
    let choices: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter_map(|a| {
            if let Action::ChooseCreatedToken { object } = a {
                Some(object)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(choices.len(), 2);
    reject(&mut g, Action::ChooseOptional { accept: false });
    branch(&mut g, Action::ChooseCreatedToken { object: choices[1] });
    assert_eq!(g.object_view(equipment).attached_to, Some(choices[1]));
}

const TREASURE: Card = Card::from_catalogue_id(5302);
const CLUE: Card = Card::from_catalogue_id(5296);
const EXTRA: ReplacementSpec = ReplacementSpec::AddTokenForSubtype {
    subtype: "Treasure",
    token: TREASURE,
};
const XORN: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, EXTRA)],
    }],
    extras: &CardExtras {
        replacement_effects: &[EXTRA],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const MIXED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: CLUE,
                amount: 1,
                tapped: false,
            },
            TokenGroupView {
                token: TREASURE,
                amount: 2,
                tapped: true,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const NO_TREASURE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokenBatch(&[
            TokenGroupView {
                token: TREASURE,
                amount: 0,
                tapped: false,
            },
            TokenGroupView {
                token: CLUE,
                amount: 1,
                tapped: false,
            },
        ])],
    ),
    ..CardRules::EMPTY
};
const COPY_ARTIFACT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 16,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
fn owned_tokens(g: &Game, player: Player, definition: Card) -> Vec<ObjectView> {
    g.observe(player.other())
        .objects
        .into_iter()
        .filter(|view| {
            view.zone == Zone::Battlefield
                && view.is_token()
                && view.card == definition
                && view.controller == player
        })
        .collect()
}

#[test]
fn treasure_replacement_adds_once_per_event_and_its_order_with_doubling_changes_the_count() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &XORN),
        (Card::Divination, &MIXED),
        (opt, &NO_TREASURE),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let xorn = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let first = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, first, None);
        settle(&mut g);
        assert!(owned_tokens(&g, p, TREASURE).is_empty());
        let empty = owned_tokens(&g, p, CLUE);
        assert_eq!(empty.len(), 1);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let mut without = g.clone();
        without.move_object(xorn, Zone::Exile);
        cast(&mut without, spell, None);
        settle(&mut without);
        assert_eq!(owned_tokens(&without, p, TREASURE).len(), 2);
        let mut twin = g.clone();
        put(&mut twin, p, "Hill Giant", Zone::Battlefield);
        cast(&mut twin, spell, None);
        passes(&mut twin);
        let add = Action::ChooseReplacement {
            source: twin.object_ref(xorn),
            ability: 0,
        };
        branch(&mut twin, add);
        settle(&mut twin);
        assert_eq!(owned_tokens(&twin, p, TREASURE).len(), 4);
        let doubler = put(&mut g, p, "Doubling Season", Zone::Battlefield);
        cast(&mut g, spell, None);
        passes(&mut g);
        for (source, count) in [(xorn, 6), (doubler, 5)] {
            let mut ordered = g.clone();
            let chosen = Action::ChooseReplacement {
                source: ordered.object_ref(source),
                ability: 0,
            };
            branch(&mut ordered, chosen);
            settle(&mut ordered);
            let treasure = owned_tokens(&ordered, p, TREASURE);
            assert_eq!(treasure.len(), count);
            assert!(treasure.iter().all(|v| v.tapped));
            assert_eq!(owned_tokens(&ordered, p, CLUE).len(), 3);
        }
    }
}

#[test]
fn only_copiable_treasure_subtypes_qualify_and_the_extra_is_a_normal_treasure() {
    use rustmage_core::engine::temporary_copy::{CopyDeadline, CopyOverrides, CopyTypes};
    let opt = Card::from_name("Opt").unwrap();
    let buried = Card::from_name("Buried Treasure").unwrap();
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &XORN), (opt, &COPY_ARTIFACT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let treasure = put(&mut g, p.other(), "Buried Treasure", Zone::Battlefield);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    let mut erased = g.clone();
    let mut recipe = CopyRecipe::new(buried);
    recipe.overrides = Some(CopyOverrides {
        types: Some(CopyTypes {
            replace: true,
            ..CopyTypes::default()
        }),
        ..CopyOverrides::NONE
    });
    erased.apply_temporary_copy(erased.object_ref(treasure), recipe, CopyDeadline::Permanent);
    assert!(!erased.has_subtype(treasure, "Treasure"));
    cast(&mut erased, spell, Some(Target::Card(treasure)));
    settle(&mut erased);
    assert_eq!(owned_tokens(&erased, p, buried).len(), 1);
    assert!(owned_tokens(&erased, p, TREASURE).is_empty());
    cast(&mut g, spell, Some(Target::Card(treasure)));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(owned_tokens(&g, p, buried).len(), 1);
    let added = owned_tokens(&g, p, TREASURE);
    assert_eq!(added.len(), 1);
    assert!(added[0].copy_recipe.is_none());
    g.state.players[p.index()].mana = [0; 6];
    let mut mana = [0; 6];
    mana[3] = 1;
    branch(
        &mut g,
        Action::ActivateMana {
            card: added[0].id,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: mana,
        },
    );
    assert_eq!(g.state.players[p.index()].mana, mana);
}
