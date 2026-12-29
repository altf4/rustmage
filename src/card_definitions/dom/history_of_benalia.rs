const KNIGHT: &[Instruction] = &[Instruction::create_tokens(Card(5259), 1)];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 1 }, KNIGHT),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, KNIGHT),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Knight")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
        ),
    ],
    ..CardRules::EMPTY
};
