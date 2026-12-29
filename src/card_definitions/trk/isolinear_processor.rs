// Official release notes: artifact source includes cards and spells in any zone.
const TAP: ActivationCost = ActivationCost::TAP;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            TAP,
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::colorless(1),
                quality: &ManaQuality::restricted(
                    ManaRestriction::ArtifactSpellOrArtifactActivation,
                ),
            })],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                generic: 2,
                mana_component: true,
                ..TAP
            },
            &[Instruction::draw(1), Instruction::discard(1)],
        ),
    ],
    ..CardRules::EMPTY
};
