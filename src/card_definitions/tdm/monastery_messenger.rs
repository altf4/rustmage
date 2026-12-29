pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(
            1,
            TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
                predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
            },
        ),
        program: &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    }],
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(4, &[ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::Blue]),
            ManaCost::with_symbols(2, &[ChoiceColor::Blue, ChoiceColor::Red]),
            ManaCost::with_symbols(4, &[ChoiceColor::White]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(2, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Red],
            ),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
