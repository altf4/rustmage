// Direct typed behavior from the pinned Oracle and XMage sources.
const MOUSE: Card = Card(5568);
const OWN_TOKEN: TargetPlan = one(TargetRule::Filtered {
    base: &TargetRule::your_permanent(0),
    predicate: &TargetPredicate::Token,
});
const COPY: &[Instruction] = &[Instruction::CreateCopyToken {
    subject: Subject::Targets,
    amount: 1,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(MOUSE, 1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: OWN_TOKEN,
            program: COPY,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: OWN_TOKEN,
            program: COPY,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 4 },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::VIGILANCE,
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
