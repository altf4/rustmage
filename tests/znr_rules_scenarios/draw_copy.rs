use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        kicker_cost: Some(ManaCost {
            colored: [0; 6],
            generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateSourceCopyWithStartingLoyalty {
            loyalty: 1,
            nonlegendary: true,
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(0),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::DrawRevealAndRemoveSourceLoyalty],
        cycling: false,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 64,
            relation: 0,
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

const fn draw_replacer(static_groups: &'static [StaticAbilityGroup]) -> CardRules {
    CardRules {
        effect: Effect::Creature(3, 3),
        static_groups,
        ..CardRules::EMPTY
    }
}

const fn draw_rule(fragments: &'static [StaticAbilityFragment]) -> StaticAbilityGroup {
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments,
    }
}

const DOUBLE: CardRules = draw_replacer(&[draw_rule(&[StaticAbilityFragment::DoubleDraw])]);
const ADD: CardRules = draw_replacer(&[draw_rule(&[
    StaticAbilityFragment::AdditionalDrawWithAtMostOneCard,
])]);
const EXILE: CardRules = draw_replacer(&[draw_rule(&[
    StaticAbilityFragment::ReplaceDrawWithTopExilePlay(1),
])]);

fn walker() -> Card {
    Card::from_name("Ajani, Caller of the Pride").unwrap()
}

fn draw(game: &mut Game, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
}

fn reveal(game: &Game, player: Player, card: CardId) -> bool {
    game.observe(player)
        .known_hand
        .iter()
        .any(|object| object.card == card)
}

#[test]
fn exact_draw_reveals_only_its_card_and_pays_available_loyalty() {
    let _rules = fixture_rules::activate(&[(walker(), &WALKER)]);
    for p in [Player::P0, Player::P1] {
        for (card, expected) in [(Card::Forest, 4), (Card::Shock, 3), (Card::HillGiant, 0)] {
            let mut game = scenario(p);
            let source = spawn(&mut game, p, walker(), Zone::Battlefield);
            game.add_counter(source, CounterKind::Loyalty, 4);
            let hidden = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
            let drawn = spawn(&mut game, p, card, Zone::Library);
            draw(&mut game, source);
            act(&mut game, Action::Pass);
            let checkpoint = game.snapshot();
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == Action::Pass)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(game.actor().unwrap(), game.revision(), index)
                .unwrap();
            act(&mut game, Action::Pass);
            assert_eq!(indexed.snapshot(), game.snapshot());
            indexed.restore(&checkpoint).unwrap();
            act(&mut indexed, Action::Pass);
            assert_eq!(indexed.snapshot(), game.snapshot());
            assert_eq!(game.object_view(drawn).zone, Zone::Hand);
            assert!(reveal(&game, p.other(), drawn));
            assert!(!reveal(&game, p.other(), hidden));
            assert_eq!(game.counter_count(source, CounterKind::Loyalty), expected);
            assert_eq!(
                game.object_view(source).zone == Zone::Graveyard,
                expected == 0
            );
        }
    }
}

#[test]
fn exact_draw_skips_reveal_and_loyalty_under_replacement_even_when_cards_are_drawn() {
    let _rules = fixture_rules::activate(&[
        (walker(), &WALKER),
        (Card::HillGiant, &DOUBLE),
        (Card::GrizzlyBears, &ADD),
        (Card::LlanowarElves, &EXILE),
    ]);
    let p = Player::P0;
    for (replacement, zone, count) in [
        (Card::HillGiant, Zone::Hand, 2),
        (Card::GrizzlyBears, Zone::Hand, 2),
        (Card::LlanowarElves, Zone::Exile, 0),
    ] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, walker(), Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 4);
        spawn(&mut game, p, replacement, Zone::Battlefield);
        let second = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
        let first = spawn(&mut game, p, Card::Shock, Zone::Library);
        draw(&mut game, source);
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, zone);
        assert!(!reveal(&game, p.other(), first));
        assert!(!reveal(&game, p.other(), second));
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, count);
    }
}

#[test]
fn a_selected_draw_replacement_keeps_resulting_draws_private() {
    let _rules = fixture_rules::activate(&[
        (walker(), &WALKER),
        (Card::HillGiant, &DOUBLE),
        (Card::GrizzlyBears, &ADD),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, walker(), Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let replacement = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let drawn = spawn(&mut game, p, Card::Shock, Zone::Library);
    draw(&mut game, source);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let action = Action::ChooseDrawReplacement {
        source: game.object_ref(replacement),
    };
    act(&mut game, action);
    settle(&mut game);
    assert!(!reveal(&game, p.other(), drawn));
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
}

#[test]
fn changing_source_incarnation_preserves_reveal_and_the_new_loyalty() {
    let _rules = fixture_rules::activate(&[(walker(), &WALKER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, walker(), Zone::Battlefield);
    game.add_counter(source, CounterKind::Loyalty, 4);
    let drawn = spawn(&mut game, p, Card::Shock, Zone::Library);
    draw(&mut game, source);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    settle(&mut game);
    assert!(reveal(&game, p.other(), drawn));
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
}

#[test]
fn kicked_entry_copies_departed_source_with_flattened_loyalty_and_legendary_exceptions() {
    let _rules = fixture_rules::activate(&[(walker(), &WALKER), (Card::Shock, &COPY)]);
    let p = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, walker(), Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.object_view(source).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
        if !kicked {
            assert!(game.state.stack.is_empty());
            continue;
        }
        assert_eq!(game.state.stack.len(), 1);
        game.move_object(source, Zone::Exile);
        let token = game.state.objects.len() as CardId;
        settle(&mut game);
        assert_eq!(game.object_view(token).zone, Zone::Battlefield);
        assert!(game.object_view(token).is_token());
        assert_eq!(game.counter_count(token, CounterKind::Loyalty), 1);
        assert_eq!(
            game.object_view(token)
                .copy_recipe
                .unwrap()
                .starting_loyalty,
            Some(1)
        );

        game.add_counter(token, CounterKind::Loyalty, 2);
        let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
        let second = game.state.objects.len() as CardId;
        cast(&mut game, spell, Some(Target::Card(token)));
        settle(&mut game);
        assert_eq!(game.object_view(token).zone, Zone::Battlefield);
        assert_eq!(game.object_view(second).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(token, CounterKind::Loyalty), 3);
        assert_eq!(game.counter_count(second, CounterKind::Loyalty), 1);
        assert_eq!(
            game.object_view(second)
                .copy_recipe
                .unwrap()
                .starting_loyalty,
            Some(1)
        );
    }
}

#[test]
fn the_loyalty_copy_reuses_the_source_recipe_at_departure() {
    let _rules = fixture_rules::activate(&[(walker(), &WALKER)]);
    let p = Player::P1;
    let tyvar = Card::from_name("Tyvar, Jubilant Brawler").unwrap();
    for (replacement, loyalty) in [(tyvar, Some(1)), (Card::GrizzlyBears, None)] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p, walker(), Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        act(&mut game, Action::ChooseKicker { pay: true });
        pay(&mut game);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.stack.len(), 1);
        game.apply_temporary_copy(
            game.object_ref(source),
            CopyRecipe::new(replacement),
            temporary_copy::CopyDeadline::EndOfTurn,
        );
        game.move_object(source, Zone::Exile);
        let token = game.state.objects.len() as CardId;
        settle(&mut game);
        let recipe = game.object_view(token).copy_recipe.unwrap();
        assert_eq!(recipe.definition, replacement);
        assert_eq!(recipe.starting_loyalty, loyalty);
        assert_eq!(
            game.counter_count(token, CounterKind::Loyalty),
            loyalty.unwrap_or(0)
        );
    }
}
