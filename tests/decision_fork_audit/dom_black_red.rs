//! Public and private exact-zone choices introduced in Dominaria.
use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    life_loss_mixed_exile(audit);
}

fn life_loss_mixed_exile(audit: &mut Audit) {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileOwnCardsOrControlledPermanentsRepeated(
                AmountValue::LifeEventAmount,
            )],
        }],
        ..CardRules::EMPTY
    };
    const LOSS: CardRules = spell(&[Instruction::LoseLife(PlayerSet::Controller, 3)]);
    let mut t = Deal::new(&["Hill Giant", "Opt", "Shock", "Murder"])
        .rules("Hill Giant", &OBSERVER)
        .rules("Opt", &LOSS)
        .start(audit);
    t.resolve("Hill Giant");
    t.resolve("Opt");
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    let hand = t.game().object_ref(t.id("Murder"));
    let hidden = t.game().object_ref(t.id("Shock"));
    let graveyard = t.game().object_ref(t.id("Opt"));
    let permanent = t.game().object_ref(t.id("Hill Giant"));
    let own = t.game().observe(P0).effect_choice.unwrap();
    let other = t.game().observe(P1).effect_choice.unwrap();
    assert_eq!(own.required, [3, 0]);
    assert!(!own.optional);
    assert!(own.candidates.contains(&hand));
    assert!(!other.candidates.contains(&hand));
    assert!(!other.candidates.contains(&hidden));
    assert!(other.candidates.contains(&graveyard));
    assert!(other.candidates.contains(&permanent));
    for object in [hand, graveyard, permanent] {
        assert_eq!(t.kind(), K::EffectChoice);
        t.act(Action::ChooseEffectObject { object });
        assert_eq!(t.game().object_view(object.card).zone, Zone::Exile);
    }
    assert_eq!(t.kind(), K::Priority);
    assert!(!t.game().observe(P1).known_hand.contains(&hidden));
}

pub(super) fn exercise_search(audit: &mut Audit) {
    const SPLIT: CardRules = spell(&[Instruction::SearchRequired(SearchSpec {
        filter: SearchFilter::Any,
        maximum: 2,
        destination: SearchDestination::ControllerChosenHandRestGraveyard,
        tapped: false,
        reveal: false,
    })]);
    let mut t = Deal::new(&["Opt"])
        .top(&["Bear Cub", "Hill Giant", "Murder"])
        .rules("Opt", &SPLIT)
        .start(audit);
    t.resolve("Opt");
    let a = t.id("Bear Cub");
    let b = t.id("Hill Giant");
    for card in [a, b] {
        t.act(Action::ChooseSearch { card });
    }
    t.act(Action::FinishSearch);
    assert_eq!(t.kind(), K::EffectSearch);
    assert_eq!(t.game().actor(), Some(P0));
    let own = t.game().observe(P0);
    let other = t.game().observe(P1);
    assert_eq!(own.search_distribution.unwrap().candidates.len(), 2);
    assert!(other.search_distribution.is_none());
    assert!(other.zone_reveals.is_empty());
    let object = t.game().object_ref(a);
    t.act(Action::ChooseSearchHand { object });
    assert_eq!(t.game().object_view(a).zone, Zone::Hand);
    assert_eq!(t.game().object_view(b).zone, Zone::Graveyard);
    assert!(
        !t.game()
            .observe(P1)
            .known_hand
            .contains(&t.game().object_ref(a))
    );
}
