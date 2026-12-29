// Protection is a removable layer-six grant lasting until the original controller's next turn.
const COLOR_PROTECTION: Keywords = Keywords::PROTECTION_WHITE
    .union(Keywords::PROTECTION_BLUE)
    .union(Keywords::PROTECTION_BLACK)
    .union(Keywords::PROTECTION_RED)
    .union(Keywords::PROTECTION_GREEN);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::CANT_BE_BLOCKED,
    deck_limit: None,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfTransforms,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::GrantKeywordsUntilNextTurn {
                subject: Subject::Targets,
                keywords: COLOR_PROTECTION,
            }],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Blue],
                    ))],
                    1,
                ),
                Instruction::TransformSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
