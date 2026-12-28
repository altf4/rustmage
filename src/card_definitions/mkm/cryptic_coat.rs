// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureEntryResult,
            Instruction::CloakLibraryTop(PlayerSet::Controller),
            Instruction::AttachSourceTo(AttachmentRecipient::EntryResult),
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Battlefield)],
        sorcery: false,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentRule(Keywords::CANT_BE_BLOCKED),
        ],
    }],
    ..CardRules::EMPTY
};
