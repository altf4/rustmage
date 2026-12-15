use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GREEN: ManaCost = ManaCost {
    colored: [0, 0, 0, 0, 1, 0],
    generic: 1,
};
const BLUE: ManaCost = ManaCost {
    colored: [0, 1, 0, 0, 0, 0],
    generic: 1,
};
const MUTATOR: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::MUTATE.union(Keywords::FLYING),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[GREEN, BLUE],
            from_graveyard: true,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfMutates,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::SourceMutations,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 5)],
        },
    ],
    ..CardRules::EMPTY
};

const HOST: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};

fn announcement(card: CardId, cost: ManaCost, origin: PaidCastOrigin) -> Action {
    Action::AnnounceMutate {
        card,
        face: CastFace::Normal,
        cost,
        origin,
        flash_surcharge: false,
    }
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_mutation(game: &mut Game, card: CardId, host: CardId, cost: ManaCost) {
    let origin = if game.object_view(card).zone == Zone::Graveyard {
        PaidCastOrigin::GraveyardMutate
    } else {
        PaidCastOrigin::Ordinary
    };
    act(game, announcement(card, cost, origin));
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Mutate
    );
}

fn seed(player: Player) -> (Game, CardId, CardId) {
    let mut game = scenario(player);
    let host = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let card = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
    (game, host, card)
}

#[test]
fn positions_retain_identity_and_are_independent_owned_decisions() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &MUTATOR),
        (Card::from_name("Bear Cub").unwrap(), &HOST),
    ]);
    let p = Player::P1;
    let (mut game, host, card) = seed(p);
    game.state.objects[host as usize].damage = 1;
    game.state.objects[host as usize].tapped = true;
    game.state.objects[host as usize].counters.plus_one = 1;
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    let old = game.object_ref(host);
    reject(
        &mut game,
        announcement(card, BLUE, PaidCastOrigin::Ordinary),
    );
    announce_mutation(&mut game, card, host, GREEN);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    passes(&mut game);
    for viewer in [p, p.other()] {
        let choice = game.observe(viewer).mutation_placement.unwrap();
        assert_eq!(choice.target, old);
        assert_eq!(choice.spell.card, card);
        assert_eq!(choice.player, p);
    }
    reject(&mut game, Action::Pass);
    let root = game.snapshot();
    let revision = game.revision();
    let place = Action::ChooseMutationPlacement { on_top: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == place)
        .unwrap();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    act(&mut raw, place);
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(game.snapshot(), root);
    game.restore(&root).unwrap();
    act(&mut game, Action::ChooseMutationPlacement { on_top: false });
    drop(indexed);
    for (mut branch, expected) in [(raw, (5, 4)), (game, (2, 6))] {
        assert_eq!(branch.object_ref(host), old);
        let view = branch.object_view(host);
        assert!(view.tapped);
        assert_eq!(view.damage, 1);
        assert!(!branch.state.objects[host as usize].summoning_sick);
        assert!(view.keywords.contains(Keywords::FLYING));
        assert!(view.keywords.contains(Keywords::VIGILANCE));
        assert_eq!(stats(&branch, host), expected);
        assert_eq!(branch.object_view(card).zone, Zone::Outside);
        assert_eq!(branch.state.stack.len(), 1);
        let merged = branch.observe(p.other()).merged_permanents;
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].components.len(), 2);
        assert_eq!(
            merged[0].components[0].object.card,
            if expected.0 == 5 { card } else { host }
        );
        settle(&mut branch);
        assert_eq!(branch.state.players[p.index()].life, 21);
    }
}

#[test]
fn an_illegal_target_enters_normally_but_a_countered_spell_never_enters() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P0;
    let (mut game, host, card) = seed(p);
    announce_mutation(&mut game, card, host, BLUE);
    let mut countered = game.clone();
    let response = put(&mut countered, p, "Essence Scatter", Zone::Hand);
    let spell_id = countered.state.stack.last().unwrap().id;
    cast(&mut countered, response, Some(Target::Spell(spell_id)));
    settle(&mut countered);
    assert_eq!(countered.object_view(card).zone, Zone::Graveyard);
    assert_eq!(countered.state.players[0].life, 20);
    let shock = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(host)));
    settle(&mut game);
    assert_eq!(game.object_view(host).zone, Zone::Graveyard);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert!(game.observe(p).merged_permanents.is_empty());
    assert_eq!(game.state.players[0].life, 25);
}

#[test]
fn mutation_targets_use_spell_ownership_and_resolution_keeps_the_host_controller() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &MUTATOR)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let card = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
    let stolen = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[stolen as usize].controller = p;
    put(&mut game, p, "Novice Inspector", Zone::Battlefield);
    let cast = announcement(card, BLUE, PaidCastOrigin::GraveyardMutate);
    reject(&mut game, cast.clone());
    let host = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.state.objects[host as usize].controller = p.other();
    assert!(game.legal_actions().contains(&cast));
    reject(&mut game, Action::AnnounceCast { card });
    announce_mutation(&mut game, card, host, BLUE);
    passes(&mut game);
    assert_eq!(game.actor(), Some(p));
    act(&mut game, Action::ChooseMutationPlacement { on_top: true });
    settle(&mut game);
    assert_eq!(game.object_view(host).controller, p.other());
    assert_eq!(game.state.players[1].life, 21);
    assert_eq!(game.state.players[0].life, 20);
}
