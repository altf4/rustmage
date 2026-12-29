pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::OncePerTurn(&TriggerCondition::DiscardedKindsOneOrMore {
            relation: CastRelation::You,
            kinds: ARTIFACT_KIND,
        }),
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            2,
        ))],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
