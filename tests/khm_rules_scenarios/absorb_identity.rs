use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const RETURN_AND_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ReturnTargetToHandRememberCopy,
            Instruction::May { skip: 1 },
            Instruction::CopyReturnedTargetToControlledSubtypeUntilEndOfTurn("Shapeshifter"),
        ],
    ),
    ..CardRules::EMPTY
};

const KINDRED_CHANGELING: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    ..CardRules::EMPTY
};

const GRANTS_ALL_TYPES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AllCreatureSubtypesAcrossZones],
    }],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_copy(game: &mut Game, player: Player, accept: bool) {
    assert!(
        matches!(game.state.pending, Pending::EffectOptional { player: chooser, .. } if chooser == player)
    );
    let action = Action::ChooseOptional { accept };
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn one_choice_copies_the_departing_creatures_recipe_to_each_controlled_shapeshifter() {
    let kindred = Card::from_name("Boggart Mischief").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &RETURN_AND_COPY),
        (kindred, &KINDRED_CHANGELING),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let model = put(&mut g, q, "Goblin Piker", Zone::Battlefield);
    g.change_controller(g.object_ref(model), p);
    let recipe = CopyRecipe::new(Card::HillGiant).with_exceptions(CopyExceptions {
        base: Some((7, 5)),
        add_keywords: Keywords::REACH,
        ..CopyExceptions::NONE
    });
    g.apply_temporary_copy(g.object_ref(model), recipe, CopyDeadline::EndOfTurn);
    g.add_counter(model, CounterKind::PlusOne, 2);
    g.state.objects[model as usize].tapped = true;
    let mascot = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    g.add_counter(mascot, CounterKind::PlusOne, 1);
    let enchantment = spawn(&mut g, q, kindred, Zone::Battlefield);
    g.change_controller(g.object_ref(enchantment), p);
    let opposing = put(&mut g, q, "Three Tree Mascot", Zone::Battlefield);
    assert!(g.has_subtype(enchantment, "Shapeshifter") && !g.is_creature(enchantment));
    assert_eq!(stats(&g, model), (9, 7));
    let old_model = g.object_ref(model);
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(model)));
    passes(&mut g);
    assert_ne!(g.object_ref(model), old_model);
    assert_eq!(g.object_view(model).zone, Zone::Hand);
    assert_eq!(g.object_view(model).owner, q);
    assert_eq!(g.object_view(model).name, "Goblin Piker");
    let mut declined = g.clone();
    choose_copy(&mut declined, p, false);
    settle(&mut declined);
    assert_eq!(declined.object_view(model).zone, Zone::Hand);
    assert_eq!(declined.object_view(mascot).name, "Three Tree Mascot");
    assert_eq!(declined.object_view(enchantment).name, "Boggart Mischief");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(mascot),
        },
    );
    choose_copy(&mut g, p, true);
    settle(&mut g);
    for recipient in [mascot, enchantment] {
        let view = g.object_view(recipient);
        assert_eq!(view.name, "Hill Giant");
        assert!(view.keywords.contains(Keywords::REACH));
        assert!(!view.tapped);
    }
    assert_eq!(stats(&g, mascot), (8, 6));
    assert_eq!(stats(&g, enchantment), (7, 5));
    assert_eq!(g.object_view(opposing).name, "Three Tree Mascot");
    let late = put(&mut g, p, "Three Tree Mascot", Zone::Hand);
    cast(&mut g, late, None);
    settle(&mut g);
    assert_eq!(g.object_view(late).name, "Three Tree Mascot");
    g.begin_step(Step::End);
    assert_eq!(g.object_view(enchantment).name, "Hill Giant");
    g.finish_cleanup();
    assert_eq!(g.object_view(enchantment).name, "Boggart Mischief");
    assert_eq!(g.object_view(mascot).name, "Three Tree Mascot");
    assert_eq!(stats(&g, mascot), (3, 2));
}

#[test]
fn a_returned_type_provider_is_gone_before_selecting_the_simultaneous_cohort() {
    let artifact = Card::from_name("Hedron Archive").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Shock, &RETURN_AND_COPY),
        (artifact, &GRANTS_ALL_TYPES),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let provider = spawn(&mut g, p, artifact, Zone::Battlefield);
    let independent = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    let dependent = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let animate = put(&mut g, p, "Mightstone's Animation", Zone::Hand);
    cast(&mut g, animate, Some(Target::Card(provider)));
    settle(&mut g);
    for id in [provider, dependent, independent] {
        assert!(g.is_creature(id) && g.has_subtype(id, "Shapeshifter"));
    }
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(provider)));
    passes(&mut g);
    assert_eq!(g.object_view(provider).zone, Zone::Hand);
    assert!(!g.has_subtype(dependent, "Shapeshifter"));
    choose_copy(&mut g, p, true);
    settle(&mut g);
    assert_eq!(g.object_view(independent).name, "Hedron Archive");
    assert!(!g.is_creature(independent));
    assert_eq!(g.object_view(dependent).name, "Grizzly Bears");
    assert!(g.has_subtype(dependent, "Shapeshifter"));
    assert_eq!(g.object_view(animate).zone, Zone::Graveyard);
    assert_eq!(g.object_view(provider).zone, Zone::Hand);
}

#[test]
fn blinking_the_target_cancels_the_whole_spell_while_an_unearthed_target_still_supplies_a_copy() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETURN_AND_COPY)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let model = put(&mut g, p, "Combat Courier", Zone::Graveyard);
    let mascot = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: model,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if g.legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut g);
    }
    settle(&mut g);
    let old = g.object_ref(model);
    assert_eq!(g.object_view(model).zone, Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(model)));
    let mut blinked = g.clone();
    let blink = put(&mut blinked, p, "Planar Incision", Zone::Hand);
    cast(&mut blinked, blink, Some(Target::Card(model)));
    settle(&mut blinked);
    assert_ne!(blinked.object_ref(model), old);
    assert_eq!(blinked.object_view(model).zone, Zone::Battlefield);
    assert_eq!(blinked.counter_count(model, CounterKind::PlusOne), 1);
    assert_eq!(blinked.object_view(mascot).name, "Three Tree Mascot");
    assert_eq!(blinked.object_view(spell).zone, Zone::Graveyard);
    passes(&mut g);
    assert_eq!(g.object_view(model).zone, Zone::Exile);
    choose_copy(&mut g, p, true);
    settle(&mut g);
    assert_eq!(g.object_view(mascot).name, "Combat Courier");
    assert!(!g.object_view(mascot).keywords.contains(Keywords::HASTE));
}
