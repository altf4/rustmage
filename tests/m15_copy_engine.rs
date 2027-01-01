use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

#[path = "m15_support/entry_copy.rs"]
mod entry_copy;
use entry_copy::COPY;

fn copy(game: &mut Game, target: Option<CardId>) -> CardId {
    let id = spawn(game, Player::P0, Card::HillGiant, Zone::Hand);
    cast(game, id, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    let object = target.map(|id| game.object_ref(id));
    act(game, Action::ChooseEntryCopy { object });
    settle(game);
    id
}

fn inherited(game: &Game, id: CardId) -> Vec<Action> {
    game.legal_actions()
        .into_iter()
        .filter(|a| matches!(a,Action::AnnounceInheritedAbility{source,..} if source.card==id))
        .collect()
}

#[test]
fn recursive_entry_copies_keep_distinct_bounce_slots_and_an_existing_retained_template() {
    const GAIN: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[Instruction::gain_life(1)],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COPY), (Card::GrizzlyBears, &GAIN)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let donor = put(&mut game, p, "Runeclaw Bear", Zone::Battlefield);
    game.apply_temporary_copy(
        game.object_ref(donor),
        CopyRecipe::new(Card::from_name("Bear Cub").unwrap()).with_exceptions(CopyExceptions {
            retained_activation: Some(RetainedCopyActivation {
                definition: Card::GrizzlyBears,
                ability: 0,
            }),
            ..CopyExceptions::NONE
        }),
        CopyDeadline::EndOfTurn,
    );
    let declined = copy(&mut game, None);
    assert!(inherited(&game, declined).is_empty());
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: declined,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let original = copy(&mut game, Some(donor));
    assert_eq!(inherited(&game, original).len(), 1);
    let repeated = copy(&mut game, Some(original));
    let actions = inherited(&game, repeated);
    assert_eq!(actions.len(), 2);
    assert_ne!(actions[0], actions[1]);
    let source = game.object_ref(repeated);
    act(&mut game, Action::AnnounceRetainedCopyAbility { source });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 21);
    for action in actions {
        let mut branch = game.clone();
        act(&mut branch, action.clone());
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(repeated).zone, Zone::Hand);
        assert!(branch.on_battlefield(original));
        reject(&mut branch, action);
    }
    let blank = put(&mut game, p, "Witness Protection", Zone::Hand);
    cast(&mut game, blank, Some(Target::Card(repeated)));
    settle(&mut game);
    assert!(inherited(&game, repeated).is_empty());
    reject(&mut game, Action::AnnounceRetainedCopyAbility { source });
}

#[test]
fn exiling_a_graveyard_target_uses_its_owners_cda_and_an_invalid_target_gains_nothing() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::graveyard(CREATURE_KIND, TargetRelation::Any)),
            &[Instruction::ExileGraveyardTargetGainToughness],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SPELL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..3 {
        put(&mut g, p.other(), "Swamp", Zone::Battlefield);
    }
    let card = put(&mut g, p.other(), "Nightmare", Zone::Graveyard);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(card)));
    let mut stale = g.clone();
    stale.move_object(card, Zone::Exile);
    stale.move_object(card, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.state.players[p.other().index()].life, 20);
}

#[test]
fn land_type_setter_removes_a_copiable_ability_until_cleanup() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COPY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Cave of the Frost Dragon", Zone::Battlefield);
    let warrior = put(&mut game, p, "Tidal Warrior", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: land,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut game);
    settle(&mut game);
    let duplicate = copy(&mut game, Some(land));
    assert_eq!(game.current_kinds(duplicate) & CREATURE_KIND, 0);
    let bounce = inherited(&game, duplicate);
    assert_eq!(bounce.len(), 1);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: warrior,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(duplicate),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.has_subtype(duplicate, "Island"));
    assert!(!game.printed_abilities_available(duplicate));
    assert!(
        inherited(&game, duplicate).is_empty(),
        "setting a land type removes copiable text"
    );
    reject(&mut game, bounce[0].clone());
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    game.begin_step(Step::Main1);
    game.state.pending = Pending::Priority;
    game.state.priority = p;
    game.state.players[p.index()].mana = [8; 6];
    assert!(game.printed_abilities_available(duplicate));
    assert_eq!(inherited(&game, duplicate), bounce);
    act(&mut game, bounce[0].clone());
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(duplicate).zone, Zone::Hand);
}
