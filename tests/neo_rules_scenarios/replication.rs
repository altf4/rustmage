use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const REPLICATE: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::NontokenArtifact),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 1,
                    colored: [0, 1, 0, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::CreateCopyToken {
                subject: Subject::Entering,
                amount: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
#[test]
fn paid_copy_uses_the_entering_artifacts_live_or_last_copiable_values() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &REPLICATE)]);
    let p = Player::P0;
    let mut root = scenario(p);
    put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let entrant = put(&mut root, p, "Gingerbrute", Zone::Hand);
    cast(&mut root, entrant, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    assert_eq!(
        root.state.stack.last().unwrap().entering_object,
        Some(root.object_ref(entrant))
    );
    let new_face = Card::from_name("Goldvein Pick").unwrap();
    for departed in [false, true] {
        let mut g = root.clone();
        g.apply_temporary_copy(
            g.object_ref(entrant),
            CopyRecipe::new(new_face),
            CopyDeadline::EndOfTurn,
        );
        g.add_counter(entrant, CounterKind::PlusOne, 3);
        if departed {
            g.move_object(entrant, Zone::Exile);
        }
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        let mut decline = g.clone();
        act(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert!(decline.state.objects.iter().all(|o| !o.is_token()));
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut g);
        let copies: Vec<_> = g
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.is_token() && o.zone == Zone::Battlefield)
            .collect();
        assert_eq!(copies.len(), 1);
        let id = copies[0].0 as CardId;
        assert_eq!(g.object_view(id).name, new_face.name());
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
        assert!(g.state.stack.is_empty() && g.state.pending_triggers.is_empty());
    }
}
