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
            ActivationCost::mana_and_tap(generic(2)),
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            &[Instruction::ReturnLinkedExileToHand],
        ),
    ],
    ..CardRules::EMPTY
};
