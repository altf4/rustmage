const RECIPIENT: TargetPlan = one(TargetRule::YOUR_CREATURE);
const BONUS: Stats = Stats {
    power: 1,
    toughness: 0,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: RECIPIENT,
        program: &[
            Instruction::AttachSource,
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(generic(1)),
            RECIPIENT,
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    ..CardRules::EMPTY
};
