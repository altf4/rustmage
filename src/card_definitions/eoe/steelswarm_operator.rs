const TAP: ActivatedAbility = ActivatedAbility::tap(&[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colored(ChoiceColor::Blue, 1),
                quality: &ManaQuality::restricted(ManaRestriction::ArtifactSpell),
            })],
            ..TAP
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colored(ChoiceColor::Blue, 2),
                quality: &ManaQuality::restricted(ManaRestriction::ArtifactActivation),
            })],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
