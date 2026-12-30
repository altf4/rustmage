const BONUS: Stats = Stats {
    power: 0,
    toughness: 1,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(BONUS),
        StaticAbilityFragment::AttachmentTrigger(0),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Related,
        )],
    )],
    activated: &[ActivatedAbility {
        sorcery: true,
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::ZERO),
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    ..CardRules::EMPTY
};
