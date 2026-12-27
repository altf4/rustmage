use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    private_entry_queues_public_reflexive(audit);
}

fn private_entry_queues_public_reflexive(audit: &mut Audit) {
    const DEFENDER: CardRules = opener(2, 2);
    const ENTRY: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            program: &[Instruction::EventObjectPowerDamage],
        }],
        ..spell(&[Instruction::SelectLibraryThenReflexiveEntry {
            effect: LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 7,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(1),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(7),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: None,
            },
            ability: 0,
            kinds: 1,
        }])
    };
    let mut t = Deal::new(&["Opt"])
        .other(&["Grizzly Bears"])
        .rules("Opt", &ENTRY)
        .rules("Grizzly Bears", &DEFENDER)
        .top(&["Hill Giant", "Mountain", "Swamp"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectLibrarySelection);
    let private = t.game().observe(P0).library_selection.unwrap();
    assert!(t.game().observe(P1).library_selection.is_none());
    let entrant = private.candidates[0].card;
    assert_eq!(t.game().object_view(entrant).card, named("Hill Giant"));
    t.act(Action::SelectLibrary { card: entrant });
    if t.game()
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        t.act(Action::FinishLibrarySelection);
    }
    assert!(t.game().observe(P0).library_selection.is_none());
    assert_eq!(t.game().object_view(entrant).zone, Zone::Battlefield);
    let recipient = t.id("Grizzly Bears");
    t.target_card("Grizzly Bears");
    t.pass();
    assert_eq!(t.game().object_view(recipient).zone, Zone::Graveyard);
}
