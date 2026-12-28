use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    mixed_named_search(audit);
    simultaneous_hand_exile(audit);
    private_top_creature(audit);
}

fn mixed_named_search(audit: &mut Audit) {
    let mut trial = Deal::new(&["Faithless Looting", "Divination", "Hill Giant"])
        .rules(
            "Divination",
            &CardRules {
                effect: Effect::Spell(
                    TargetPlan::NONE,
                    &[Instruction::SearchLibraryGraveyardDifferentNames(
                        SearchSpec {
                            filter: SearchFilter::AnyOf(&[
                                SearchFilter::Name("Hill Giant"),
                                SearchFilter::Name("Llanowar Elves"),
                            ]),
                            maximum: 2,
                            destination: SearchDestination::Hand,
                            tapped: false,
                            reveal: true,
                        },
                    )],
                ),
                ..CardRules::EMPTY
            },
        )
        .top(&["Island", "Island", "Llanowar Elves"])
        .start(audit);
    let giant = trial.id("Hill Giant");
    trial.resolve("Faithless Looting");
    trial.act(Action::Discard { card: giant });
    trial.act(Action::Discard {
        card: trial.id("Forest"),
    });
    trial.resolve("Divination");
    assert_eq!(trial.kind(), K::EffectSearch);
    trial.reject(Action::FinishSearch);
    trial.act(Action::ChooseSearch { card: giant });
    assert_eq!(trial.game().object_view(giant).zone, Zone::Graveyard);
    assert!(trial.game().observe(P1).search_choice.is_none());
    trial.act(Action::FinishSearch);
    assert_eq!(trial.game().object_view(giant).zone, Zone::Hand);
}

fn simultaneous_hand_exile(audit: &mut Audit) {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[Instruction::OpponentExilesHandCards(2)]),
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&["Opt"])
        .other(&["Hill Giant", "Shock", "Bear Cub"])
        .rules("Opt", &EXILE)
        .start(audit);
    let first = trial.id("Hill Giant");
    let second = trial.id("Shock");
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::HandCardChoice);
    assert_eq!(trial.game().actor(), Some(P1));
    let choice = |object| Action::ChooseHandCard {
        object: Some(object),
    };
    let first_choice = choice(trial.game().object_ref(first));
    let second_choice = choice(trial.game().object_ref(second));
    trial.act(first_choice.clone());
    assert!(trial.game().observe(P0).hand_choice.is_none());
    assert_eq!(trial.game().object_view(first).zone, Zone::Hand);
    trial.reject(first_choice);
    trial.act(second_choice);
    assert_eq!(trial.game().object_view(first).zone, Zone::Exile);
    assert_eq!(trial.game().object_view(second).zone, Zone::Exile);
}

fn private_top_creature(audit: &mut Audit) {
    const ENTRY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::LookTopMayPutCreatureOntoBattlefieldElseHand],
        ),
        ..CardRules::EMPTY
    };
    let mut trial = Deal::new(&["Opt"])
        .rules("Opt", &ENTRY)
        .top(&["Bear Cub"])
        .start(audit);
    trial.resolve("Opt");
    assert_eq!(trial.kind(), K::EffectLibrarySelection);
    let top = trial
        .game()
        .observe(P0)
        .library_selection
        .unwrap()
        .remaining[0]
        .id;
    assert!(trial.game().observe(P1).library_selection.is_none());
    trial.act(Action::SelectLibrary { card: top });
    assert_eq!(trial.game().object_view(top).zone, Zone::Library);
    trial.act(Action::FinishLibrarySelection);
    assert_eq!(trial.game().object_view(top).zone, Zone::Battlefield);
}
