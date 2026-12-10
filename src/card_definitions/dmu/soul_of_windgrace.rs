const DISCARD_LAND: AdditionalCost = AdditionalCost {
    kind: EffectChoiceKind::Discard,
    filter: SacrificeFilter {
        keywords: Keywords::NONE,
        source_only: false,
        kinds: 2,
        nonland: false,
        other: false,
        tokens: None,
        artifact_enchantment_or_token: false,
        subtype: None,
    },
};
const fn ability(colored: Mana, generic: u32, program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        cost: ActivationCost {
            colored,
            generic,
            mana_component: true,
            additional: Some(DISCARD_LAND),
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::MayChooseAnyGraveyardLandReturn { tapped: true }],
    }],
    activated: &[
        ability(
            [0, 0, 0, 0, 1, 0],
            0,
            &[Instruction::GainLife(PlayerSet::Controller, 3)],
        ),
        ability(
            [0, 0, 0, 1, 0, 0],
            1,
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        ability(
            [0, 0, 1, 0, 0, 0],
            2,
            &[
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::INDESTRUCTIBLE,
                },
                Instruction::TapSource,
            ],
        ),
    ],
    ..CardRules::EMPTY
};
