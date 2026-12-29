// The attacking creature must be different from the exact triggering land.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::OTHER_CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::Untap(Subject::Targets),
        ],
    }],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::RED | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Red, ChoiceColor::Green],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Dinosaur"]),
                    base: Some((3, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(8 | 16),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
