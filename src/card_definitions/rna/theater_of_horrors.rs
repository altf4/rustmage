// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLinkedExileOnOwnTurnAfterOpponentLifeLoss],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::ExileTopLibrary {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(1),
            result: LibraryExile::Link,
        }],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        one(TargetRule::Union(&[
            TargetRule::OPPONENT,
            TargetRule::PLANESWALKER,
        ])),
        &[Instruction::damage(1)],
    )],
    ..CardRules::EMPTY
};
