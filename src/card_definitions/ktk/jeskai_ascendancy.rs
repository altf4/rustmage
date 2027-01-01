const NONCREATURE: TriggerCondition = TriggerCondition::SpellCast {
    relation: CastRelation::You,
    filter: CastFilter::Noncreature,
    ordinal: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            NONCREATURE,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::ModifyThenUntap {
                    stats: Stats {
                        power: 1,
                        toughness: 1,
                    },
                    keywords: Keywords::NONE,
                },
            )],
        ),
        TriggeredAbility::untargeted(
            NONCREATURE,
            &[
                Instruction::may_if(OptionalCondition::CanDraw, 2),
                Instruction::draw(1),
                Instruction::discard(1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
