//! Exact target-movement and sacrifice receipts used by Dragons of Tarkir.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const RENEWAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::ReturnGraveyardTargetAndShrink {
            returned_group: 0,
            creature_group: 1,
        }],
    ),
    ..CardRules::EMPTY
};

const VISION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::in_your_graveyard(
            INSTANT_KIND | SORCERY_KIND,
        ))),
        &[
            Instruction::RETURN_TO_HAND_REMEMBERING_MANA_VALUE,
            Instruction::damage_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                AmountValue::MovedCount,
            ),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

const WOUND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeColorsAndCount(colors::GREEN | colors::WHITE),
                players: PlayerSet::Targeted,
                filter: SacrificeFilter::CREATURE,
                amount: AmountValue::Fixed(1),
                optional_skip: None,
            },
            Instruction::if_any_counted(1),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};

struct PreventMove;

impl PreventMove {
    fn of(object: ObjectRef) -> Self {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(object)));
        Self
    }
}

impl Drop for PreventMove {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
    }
}

#[test]
fn graveyard_return_uses_the_returned_creatures_signed_toughness_and_both_exact_targets() {
    const WALL: CardRules = CardRules {
        effect: Effect::Creature(0, 4),
        ..CardRules::EMPTY
    };
    const NEGATIVE: CardRules = CardRules {
        effect: Effect::Creature(0, -2),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &RENEWAL),
        (Card::GrizzlyBears, &WALL),
        (Card::HillGiant, &NEGATIVE),
    ]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, Card::Shock, Zone::Hand);
    let returned = spawn(&mut game, P, Card::GrizzlyBears, Zone::Graveyard);
    let target = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let mut negative = game.clone();
    let negative_card = spawn(&mut negative, P, Card::HillGiant, Zone::Graveyard);
    announce(
        &mut negative,
        spell,
        &[Target::Card(negative_card), Target::Card(target)],
    );
    settle(&mut negative);
    assert_eq!(negative.object_view(negative_card).zone, Zone::Hand);
    assert_eq!(stats(&negative, target), (8, 8));

    announce(
        &mut game,
        spell,
        &[Target::Card(returned), Target::Card(target)],
    );

    let mut prevented = game.clone();
    {
        let _prevent = PreventMove::of(game.object_ref(returned));
        settle(&mut prevented);
    }
    assert_eq!(prevented.object_view(returned).zone, Zone::Graveyard);
    assert_eq!(stats(&prevented, target), (6, 6));

    let mut stale_card = game.clone();
    stale_card.move_object(returned, Zone::Exile);
    stale_card.move_object(returned, Zone::Graveyard);
    settle(&mut stale_card);
    assert_eq!(stale_card.object_view(returned).zone, Zone::Graveyard);
    assert_eq!(stats(&stale_card, target), (6, 6));

    let mut stale_creature = game.clone();
    stale_creature.move_object(target, Zone::Exile);
    stale_creature.move_object(target, Zone::Battlefield);
    settle(&mut stale_creature);
    assert_eq!(stale_creature.object_view(returned).zone, Zone::Hand);
    assert_eq!(stats(&stale_creature, target), (6, 6));

    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Hand);
    assert_eq!(stats(&game, target), (2, 2));
    let turn = game.state.turn;
    game.begin_step(Step::End);
    game.give_priority();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.turn, turn + 1);
    assert_eq!(stats(&game, target), (6, 6));
}

#[test]
fn graveyard_return_samples_the_whole_split_cards_value_even_if_the_move_is_prevented() {
    let spell_card = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell_card, &VISION)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, spell_card, Zone::Hand);
    let returned = put(&mut game, P, "Fire // Ice", Zone::Graveyard);
    let first = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let second = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let ally = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    announce(&mut game, spell, &[Target::Card(returned)]);

    let mut stale = game.clone();
    stale.move_object(returned, Zone::Exile);
    stale.move_object(returned, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(stale.object_view(first).damage, 0);
    assert_eq!(stale.object_view(second).damage, 0);

    let mut prevented = game.clone();
    {
        let _prevent = PreventMove::of(game.object_ref(returned));
        settle(&mut prevented);
    }
    assert_eq!(prevented.object_view(returned).zone, Zone::Graveyard);

    settle(&mut game);
    assert_eq!(game.object_view(returned).zone, Zone::Hand);
    for branch in [game, prevented] {
        assert_eq!(branch.object_view(spell).zone, Zone::Exile);
        assert_eq!(branch.object_view(first).damage, 4);
        assert_eq!(branch.object_view(second).damage, 4);
        assert_eq!(branch.object_view(ally).damage, 0);
        assert_eq!(branch.state.players[Q.index()].life, 20);
    }
}

#[test]
fn opponent_chooses_one_green_or_white_creature_without_targeting_it() {
    let spell_card = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(spell_card, &WOUND)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, spell_card, Zone::Hand);
    let green = put(&mut game, Q, "Paradise Druid", Zone::Battlefield);
    let white = put(&mut game, Q, "Inspiring Overseer", Zone::Battlefield);
    let both = put(&mut game, Q, "Good-Fortune Unicorn", Zone::Battlefield);
    let wrong_color = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    let noncreature = put(&mut game, Q, "Glorious Anthem", Zone::Battlefield);
    let wrong_player = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    announce(&mut game, spell, &[Target::Player(Q)]);

    let mut unable = game.clone();
    for id in [green, white, both] {
        unable.move_object(id, Zone::Exile);
    }
    settle(&mut unable);
    assert_eq!(unable.state.players[Q.index()].life, 20);

    let mut prohibited = game.clone();
    let tamiyo = put(
        &mut prohibited,
        Q,
        "Tamiyo, Collector of Tales",
        Zone::Battlefield,
    );
    prohibited.add_counter(tamiyo, CounterKind::Loyalty, 5);
    settle(&mut prohibited);
    assert_eq!(prohibited.object_view(tamiyo).zone, Zone::Battlefield);
    assert_eq!(prohibited.state.players[Q.index()].life, 20);
    assert_eq!(prohibited.object_view(green).zone, Zone::Battlefield);

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(Q));
    assert!(game.keywords(green).contains(Keywords::HEXPROOF));
    let sacrifice = |id| Action::Sacrifice {
        object: game.object_ref(id),
    };
    let menu: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter(|action| matches!(action, Action::Sacrifice { .. }))
        .collect();
    assert_eq!(menu, [sacrifice(green), sacrifice(white), sacrifice(both)]);
    let green_action = sacrifice(green);
    for illegal in [wrong_color, wrong_player, noncreature].map(sacrifice) {
        reject(&mut game, illegal);
    }

    let mut prevented = game.clone();
    {
        let _prevent = PreventMove::of(game.object_ref(green));
        act(&mut prevented, green_action.clone());
    }
    assert_eq!(prevented.object_view(green).zone, Zone::Battlefield);
    assert_eq!(prevented.state.players[Q.index()].life, 20);

    put(&mut game, P, "Rest in Peace", Zone::Battlefield);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &green_action)
        .unwrap();
    let mut fork = scenario(P);
    fork.restore(&saved).unwrap();
    fork.apply_index(Q, fork.revision(), index).unwrap();
    assert_eq!(game.snapshot(), saved);
    act(&mut game, green_action);
    assert_eq!(game.snapshot(), fork.snapshot());
    assert_eq!(game.object_view(green).zone, Zone::Exile);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[Q.index()].life, 18);
}
