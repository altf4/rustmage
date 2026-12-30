// Direct typed behavior from the pinned Oracle and XMage sources.
const DRAW: &[Instruction] = &[Instruction::draw(1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(DRAW),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::ManaValueMinimum {
                    filter: &CastFilter::Any,
                    minimum: 5,
                },
                ordinal: None,
            },
            DRAW,
        ),
    ],
    ..CardRules::EMPTY
};
