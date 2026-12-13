const COLORS: Mana = [1, 1, 1, 1, 1, 0];
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ControllerCannotCastPermanentSpells],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 4,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::AddMana(ManaProduction::Fixed(COLORS)),
            Instruction::CopyNextSpell { ability: 0 },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedSpellCastAny,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileUntilLesserInstantSorceryCastFreeThisTurn],
    }],
    ..CardRules::EMPTY
};
