const OWN_PERMANENT_CARD: TargetRule = TargetRule::Object(ObjectTarget {
    kinds: PERMANENT_KINDS,
    max_mana: 3,
    ..ObjectTarget::YOUR_GRAVEYARD
});

const HAS_MOUNT: StepGuard = StepGuard::Expression {
    value: StatValue::Count(CountFilter {
        subtype: Some("Mount"),
        ..CountFilter::controlled(0)
    }),
    minimum: Some(1),
    maximum: None,
};

const KEYWORDS: Keywords = Keywords::FLYING.union(Keywords::VIGILANCE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: KEYWORDS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(OWN_PERMANENT_CARD),
        program: &[
            Instruction::If {
                guard: HAS_MOUNT,
                skip: 2,
            },
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::Skip(1),
            Instruction::RETURN_TO_HAND,
        ],
    }],
    ..CardRules::EMPTY
};
