pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(12, 12),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfCast,
            &[Instruction::affect_group(
                BattlefieldGroup::YOUR_LANDS,
                BattlefieldGroupEffect::UNTAP,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Ward,
            &[Instruction::CounterRelatedUnlessSacrifice {
                filter: SacrificeFilter::ANY,
                amount: 3,
            }],
        ),
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                exile_self: true,
                ..ActivationCost::mana(generic(3))
            },
            one(TargetRule::LAND),
            &[Instruction::GrantLandManaUntilSourceCast],
        )
    }],
    ..CardRules::EMPTY
};
