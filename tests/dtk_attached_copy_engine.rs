//! Temporary copies read the current or last exact Aura bearer.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardRules, one},
        *,
    },
    engine::*,
};

const MIRROR: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::AttachedAttacks,
            &[
                Instruction::may(1),
                Instruction::CreateCopyTokenUntilEndOfCombat {
                    subject: Subject::Attached,
                    amount: 1,
                    ability: 1,
                },
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ExileDelayedBattlefieldObjects],
        ),
    ],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn copy_tokens(game: &Game, player: Player, skip: ObjectRef) -> Vec<ObjectView> {
    game.observe(player)
        .objects
        .into_iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == player
                && o.token.is_some()
                && o.reference != skip
        })
        .collect()
}

#[test]
fn mirror_uses_changed_or_last_bearer_and_exiles_only_its_actual_combat_cohort() {
    let mirror = Card::from_name("Curious Obsession").unwrap();
    let _fixture = fixture_rules::activate(&[(mirror, &MIRROR)]);
    let defender = Player::P0;
    let attacker = defender.other();
    let mut game = scenario(defender);
    let old = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    let new = put(&mut game, attacker, "Hill Giant", Zone::Battlefield);
    let new_ref = game.object_ref(new);
    let aura = spawn(&mut game, defender, mirror, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(old)));
    settle(&mut game);
    let aura_ref = game.object_ref(aura);
    let original = game.object_view(old).card;
    let replacement = game.object_view(new).card;
    let existing = game.state.objects.len() as CardId;
    game.stage_copy_creation(defender, CopyRecipe::new(original), 1);
    game.advance_replacements(true);
    game.advance_entries();
    let existing = game.object_ref(existing);
    put(
        &mut game,
        defender,
        "Anointed Procession",
        Zone::Battlefield,
    );

    game.state.active = attacker;
    game.give_priority();
    for _ in 0..12 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(&mut game, Action::Pass);
    }
    act(&mut game, Action::Attack { card: old });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    let checkpoint = game.snapshot();

    let mut live = game.clone();
    live.move_exact_source_aura(aura_ref, new_ref);
    passes(&mut live);
    assert_eq!(live.actor(), Some(defender));
    act(&mut live, Action::ChooseOptional { accept: true });
    let changed = copy_tokens(&live, defender, existing);
    assert_eq!(changed.len(), 2);
    assert!(changed.iter().all(|token| token.card == replacement));

    let mut departed = game.clone();
    departed.move_exact_source_aura(aura_ref, new_ref);
    departed.move_object(aura, Zone::Exile);
    departed.move_object(new, Zone::Graveyard);
    passes(&mut departed);
    assert_eq!(departed.actor(), Some(defender));
    act(&mut departed, Action::ChooseOptional { accept: true });
    let copies = copy_tokens(&departed, defender, existing);
    assert_eq!(copies.len(), 2);
    assert!(copies.iter().all(|token| token.card == replacement));

    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    assert!(copy_tokens(&game, defender, existing).is_empty());
    game.restore(&checkpoint).unwrap();
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    let copies = copy_tokens(&game, defender, existing);
    assert_eq!(copies.len(), 2);
    assert!(
        copies
            .iter()
            .all(|token| token.card == original && !token.tapped)
    );
    game.move_object(aura, Zone::Exile);

    passes(&mut game);
    assert_eq!(game.state.pending, Pending::Blockers);
    assert!(game.legal_actions().contains(&Action::Block {
        blocker: copies[0].id,
        attacker: old,
    }));
    act(&mut game, Action::FinishBlockers);
    for _ in 0..15 {
        if copy_tokens(&game, defender, existing).is_empty() {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert!(copy_tokens(&game, defender, existing).is_empty());
    assert_eq!(game.object_ref(existing.card), existing);
    assert_eq!(game.object_view(existing.card).zone, Zone::Battlefield);
}
