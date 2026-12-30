//! Rules fixtures for the shared Amass continuation before WAR catalogue linkage.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const AMASS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::Amass {
                player: PlayerSet::Controller,
                amount: AmountValue::Fixed(2),
                subtype: &["Zombie"],
                remember: true,
            },
            Instruction::DamageNonArmiesFromAmassedArmy,
        ],
    ),
    ..CardRules::EMPTY
};

const REPLACE: ReplacementSpec = ReplacementSpec::ReplaceTokens(Card::DrakeToken);
const SUBSTITUTE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REPLACE)],
    }],
    ..CardRules::EMPTY
};

fn army(game: &mut Game, player: Player, counters: u64) -> CardId {
    let id = spawn(game, player, Card::GoblinArmyToken, Zone::Battlefield);
    game.state.objects[id as usize].counters.plus_one = counters;
    id
}

fn choose_army_actions(game: &Game) -> Vec<ObjectRef> {
    game.legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseArmy { object } => Some(object),
            _ => None,
        })
        .collect()
}

fn assert_army_choice(game: &Game, amount: u64, subtype: &'static [&'static str; 1]) {
    let candidates = choose_army_actions(game);
    for viewer in [P, Q] {
        let choice = game.observe(viewer).effect_choice.unwrap();
        assert_eq!(
            choice.kind,
            EffectChoiceKind::AmassArmy {
                amount,
                subtype,
                remember: true,
            }
        );
        assert_eq!(choice.candidates, candidates);
    }
}

fn begin_amass(game: &mut Game) {
    let spell = put(game, P, "Shock", Zone::Hand);
    cast(game, spell, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn amass_waits_for_replaced_entry_and_counters_before_subtype_and_damage() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &AMASS)]);
    let mut game = scenario(P);
    put(&mut game, P, "Doubling Season", Zone::Battlefield);
    let victim = put(&mut game, Q, "Hill Giant", Zone::Battlefield);
    begin_amass(&mut game);

    assert_army_choice(&game, 2, &["Zombie"]);
    let [first, second]: [ObjectRef; 2] = choose_army_actions(&game).try_into().unwrap();
    for token in [first, second] {
        let token = game.object_view(token.card);
        assert_eq!(token.zone, Zone::Battlefield);
        assert_eq!(token.card, Card::GoblinArmyToken);
        assert_eq!((token.power, token.toughness), (0, 0));
        assert!(!token.has_subtype("Zombie"));
    }
    reject(
        &mut game,
        Action::ChooseArmy {
            object: ObjectRef {
                generation: second.generation + 1,
                ..second
            },
        },
    );
    let choice = Action::ChooseArmy { object: second };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut game, choice.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, choice);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.counter_count(second.card, CounterKind::PlusOne), 4);
    let chosen = game.object_view(second.card);
    assert!(
        chosen.has_subtype("Goblin") && chosen.has_subtype("Zombie") && chosen.has_subtype("Army")
    );
    assert!(
        !game
            .copiable_recipe(second)
            .definition
            .has_subtype("Zombie")
    );
    assert_ne!(game.object_view(first.card).zone, Zone::Battlefield);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn the_exact_amassed_army_deals_damage_even_when_growth_is_prohibited() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &AMASS)]);
    let mut game = scenario(P);
    let first = army(&mut game, P, 1);
    let second = army(&mut game, P, 2);
    let opposing_army = army(&mut game, Q, 1);
    game.state.objects[second as usize].gained_keywords = Keywords::LIFELINK;
    let beetle = put(&mut game, Q, "Blightbeetle", Zone::Battlefield);
    let ally = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    begin_amass(&mut game);

    let second_object = game.object_ref(second);
    assert_eq!(
        choose_army_actions(&game),
        [game.object_ref(first), second_object]
    );
    let enemy_object = game.object_ref(opposing_army);
    reject(
        &mut game,
        Action::ChooseArmy {
            object: enemy_object,
        },
    );
    act(
        &mut game,
        Action::ChooseArmy {
            object: second_object,
        },
    );
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 2);
    assert!(game.object_view(second).has_subtype("Zombie"));
    assert!(!game.object_view(first).has_subtype("Zombie"));
    for id in [first, second, opposing_army] {
        assert_eq!(game.object_view(id).damage, 0);
    }
    assert_eq!(game.object_view(ally).damage, 2);
    assert_eq!(game.object_view(beetle).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 26);
}

#[test]
fn replacing_creation_with_a_non_army_leaves_no_amassed_dealer() {
    let provider = Card::from_name("Doubling Season").unwrap();
    let _rules = fixture_rules::activate(&[(provider, &SUBSTITUTE), (Card::Shock, &AMASS)]);
    let mut game = scenario(P);
    spawn(&mut game, P, provider, Zone::Battlefield);
    let opposing_army = army(&mut game, Q, 2);
    let victim = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    begin_amass(&mut game);
    settle(&mut game);
    assert!(choose_army_actions(&game).is_empty());
    assert!(game.state.objects.iter().any(|object| {
        object.card == Card::DrakeToken
            && object.zone == Zone::Battlefield
            && object.controller == P
    }));
    assert!(!game.object_view(opposing_army).has_subtype("Zombie"));
    assert_eq!(game.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(game.object_view(victim).damage, 0);
}

#[test]
fn existing_goblin_amass_still_attaches_to_the_exact_selected_army_after_counters() {
    let mut game = scenario(P);
    let first = army(&mut game, P, 1);
    let second = army(&mut game, P, 2);
    put(&mut game, P, "Doubling Season", Zone::Battlefield);
    let equipment = put(&mut game, P, "Goblin Plate Mail", Zone::Hand);
    cast(&mut game, equipment, None);
    for _ in 0..4 {
        act(&mut game, Action::Pass);
    }
    assert_army_choice(&game, 1, &["Goblin"]);
    let chosen = game.object_ref(second);
    assert_eq!(choose_army_actions(&game), [game.object_ref(first), chosen]);
    let checkpoint = game.snapshot();
    let choice = Action::ChooseArmy { object: chosen };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == choice)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(P, indexed.revision(), index).unwrap();
    act(&mut game, choice.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, choice);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.object_view(equipment).attached_to, Some(chosen));
    assert_eq!(game.counter_count(second, CounterKind::PlusOne), 4);
    assert_eq!(game.counter_count(first, CounterKind::PlusOne), 1);
}
