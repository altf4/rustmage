//! The damage and destruction receipts precede the spells' second instructions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const WALKER: u8 = PLANESWALKER_KIND as u8;

const fn targets(zone: TargetZone, kinds: u8) -> TargetPlan {
    TargetPlan::Single(TargetSpec {
        rule: TargetRule::Object {
            zone,
            relation: -1,
            kinds,
            nonland: false,
            other: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        min: 0,
        max: usize::MAX,
    })
}

const COMMAND: CardRules = CardRules {
    effect: Effect::Spell(
        targets(TargetZone::Graveyard, 1 | WALKER),
        &[
            Instruction::DamagePlayersScaled(
                PlayerSet::Controller,
                AmountValue::TargetCardsTotalManaValue(0),
            ),
            Instruction::ReturnToBattlefieldUnderControl,
        ],
    ),
    ..CardRules::EMPTY
};

const ELDER: CardRules = CardRules {
    effect: Effect::Spell(
        targets(TargetZone::Battlefield, WALKER),
        &[
            Instruction::DestroyCounted {
                kinds: PLANESWALKER_KIND,
            },
            Instruction::ChooseControlledPermanentForCounters {
                filter: SacrificeFilter {
                    kinds: WALKER,
                    nonland: false,
                    other: false,
                    source_only: false,
                    keywords: Keywords::NONE,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                kind: CounterKind::Loyalty,
                amount: AmountValue::Multiple {
                    value: &AmountValue::MovedCount,
                    factor: 2,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};

const PREVENTION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventPlayerDamageThisTurn],
    ),
    ..CardRules::EMPTY
};

const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControllerDamageToEnchantedCreature;
const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(
        TargetRule::creature_you_control(),
    ))),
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
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REDIRECT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn spell(game: &mut Game, victims: &[CardId]) -> CardId {
    let spell = put(game, P, "Shock", Zone::Hand);
    let victims: Vec<_> = victims.iter().copied().map(Target::Card).collect();
    announce(game, spell, &victims);
    spell
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn order_triggers(game: &mut Game) {
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PutTrigger { .. }))
    {
        act(game, action);
    }
}

fn walker(game: &mut Game, player: Player, card: &str) -> CardId {
    let id = put(game, player, card, Zone::Battlefield);
    game.add_counter(id, CounterKind::Loyalty, 3);
    id
}

#[test]
fn command_counts_only_legal_cards_and_reanimates_them_before_the_lethal_life_check() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COMMAND)]);
    let mut game = scenario(P);
    game.state.players[P.index()].life = 1;
    let savior = put(&mut game, Q, "Herald of Eternal Dawn", Zone::Graveyard);
    let walker = put(&mut game, Q, "Chandra, Awakened Inferno", Zone::Graveyard);
    let knight = put(&mut game, P, "Corpse Knight", Zone::Graveyard);
    let serpent = put(&mut game, P, "Stonecoil Serpent", Zone::Graveyard);
    let stale = put(&mut game, Q, "Shivan Dragon", Zone::Graveyard);
    let serpent_before = game.object_ref(serpent);
    let spell = spell(&mut game, &[savior, walker, knight, serpent, stale]);
    game.move_object(stale, Zone::Exile);
    game.move_object(stale, Zone::Graveyard);
    pass_pair(&mut game);

    assert_eq!(game.state.players[P.index()].life, -14);
    assert_eq!(game.outcome(), None);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    for id in [savior, walker, knight] {
        let entered = game.object_view(id);
        assert_eq!(
            (entered.zone, entered.controller, entered.tapped),
            (Zone::Battlefield, P, false)
        );
    }
    assert_eq!(game.object_view(savior).owner, Q);
    assert_eq!(game.object_view(walker).owner, Q);
    assert_eq!(game.object_view(stale).zone, Zone::Graveyard);
    assert_eq!(game.object_view(serpent).zone, Zone::Graveyard);
    assert_eq!(
        game.object_ref(serpent).generation,
        serpent_before.generation + 2
    );
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[Q.index()].life, 18);
}

#[test]
fn damage_prevention_and_redirection_do_not_change_commands_graveyard_cohort() {
    let opt = Card::from_name("Opt").unwrap();
    let redirect = Card::from_name("Pacifism").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &COMMAND),
        (opt, &PREVENTION),
        (redirect, &AURA),
    ]);
    for prevent in [false, true] {
        let mut game = scenario(P);
        let recipient = put(&mut game, P, "Hill Giant", Zone::Battlefield);
        if prevent {
            let shield = put(&mut game, P, "Opt", Zone::Hand);
            cast(&mut game, shield, None);
            settle(&mut game);
        } else {
            let aura = spawn(&mut game, P, redirect, Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(game.object_ref(recipient));
        }

        let bear = put(&mut game, Q, "Bear Cub", Zone::Graveyard);
        spell(&mut game, &[bear]);
        settle(&mut game);
        assert_eq!(game.state.players[P.index()].life, 20);
        assert_eq!(
            game.object_view(recipient).damage,
            if prevent { 0 } else { 2 }
        );
        let bear = game.object_view(bear);
        assert_eq!(
            (bear.zone, bear.controller, bear.owner),
            (Zone::Battlefield, P, Q)
        );
    }
}

#[test]
fn elderspell_counts_redirected_destruction_but_excludes_shields_and_indestructible() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &ELDER)]);
    let mut game = scenario(P);
    let chosen = walker(&mut game, P, "Chandra, Awakened Inferno");
    game.state.objects[chosen as usize].gained_keywords =
        Keywords::protection_from_color(ChoiceColor::Red);
    let another = walker(&mut game, P, "Chandra, Flame's Fury");
    let own_victim = walker(&mut game, P, "Vivien, Arkbow Ranger");
    let foreign_victim = walker(&mut game, Q, "Ajani, Strength of the Pride");
    let shielded = walker(&mut game, Q, "Mu Yanling, Sky Dancer");
    game.add_counter(shielded, CounterKind::Shield, 1);
    let durable = walker(&mut game, Q, "Sorin, Vampire Lord");
    game.state.objects[durable as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    put(&mut game, P, "Leyline of the Void", Zone::Battlefield);
    spell(&mut game, &[own_victim, foreign_victim, shielded, durable]);
    pass_pair(&mut game);
    assert_eq!(game.object_view(own_victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign_victim).zone, Zone::Exile);
    assert_eq!(game.object_view(shielded).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(shielded, CounterKind::Shield), 0);
    assert_eq!(game.object_view(durable).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(chosen, CounterKind::Loyalty), 3);
    let action = Action::ChooseEffectObject {
        object: game.object_ref(chosen),
    };
    let opposing = game.object_ref(shielded);
    reject(&mut game, Action::ChooseEffectObject { object: opposing });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(chosen),
        },
    );
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.counter_count(chosen, CounterKind::Loyalty), 7);
    assert_eq!(game.counter_count(another, CounterKind::Loyalty), 3);
}

#[test]
fn elderspell_allows_zero_targets_and_destruction_without_a_controlled_recipient() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &ELDER)]);
    let mut game = scenario(P);
    let own = walker(&mut game, P, "Chandra, Awakened Inferno");
    spell(&mut game, &[]);
    pass_pair(&mut game);
    let own_ref = game.object_ref(own);
    act(&mut game, Action::ChooseEffectObject { object: own_ref });
    assert_eq!(game.counter_count(own, CounterKind::Loyalty), 3);

    let mut game = scenario(P);
    let foreign = walker(&mut game, Q, "Chandra, Awakened Inferno");
    spell(&mut game, &[foreign]);
    settle(&mut game);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
}
