pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 0, 0, 0, 0, 1]),
            quality: &ManaQuality {
                restriction: ManaRestriction::FaceDownSpellOrManifestOrMorph,
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        },
    )])],
    ..CardRules::EMPTY
};
