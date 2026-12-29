pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::ExileGraveyardArrival {
            from: TriggerObject::Event,
            result: ArrivalExile::Link,
        }],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(4))
            },
            &[Instruction::ReturnLinkedExileToHand],
        ),
    ],
    ..CardRules::EMPTY
};
