//! A payment can use floating mana and sources with a self-contained cost.
//! Other mana abilities are still available to the player at priority. In
//! particular, an ordinary trigger is not part of the activation cost.
use super::*;
use crate::cards::{ActivationOrigin, StaticAbilityFragment};

/// Triggering an ability is harmless here. Replacing a payment or its
/// resulting life loss can invalidate every later cost in the proposed plan.
/// Read possible providers once, outside the inventory loop. Include disabled
/// providers because a payment can expose them.
pub(super) fn life_costs_simple<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
) -> bool {
    independent_life_payments(world, actor, false)
}

/// A locked bill can exclude a lethal-loss replacement if every prefix,
/// including the entire bill, leaves life above zero. An open mana search
/// has no such bound on the cost of further activations.
pub(super) fn independent_life_payments<W: ability_world::CharacteristicWorld + ?Sized>(
    world: &W,
    actor: Player,
    nonlethal: bool,
) -> bool {
    !world.static_sources().iter().any(|&id| {
        let source = world.object(id);
        source.zone == Zone::Battlefield
            && world.definition(id).static_fragments().any(|f| match f {
                StaticAbilityFragment::OpponentLifeLossDoubleOnOwnTurn => {
                    source.controller != actor && source.controller == world.game().state.active
                }
                StaticAbilityFragment::ReplaceLifePaymentWithLibraryExile => {
                    source.controller == actor
                }
                StaticAbilityFragment::TransformOnLethalLifeLoss { .. } => {
                    !nonlethal && source.controller == actor
                }
                _ => false,
            })
    })
}

pub(super) fn recipe(recipe: ManaProduction) -> bool {
    matches!(
        recipe.base(),
        ManaProduction::Fixed(_)
            | ManaProduction::Choice { .. }
            | ManaProduction::ChosenColor(_)
            | ManaProduction::CommanderIdentity
            | ManaProduction::CountSubtype { .. }
            | ManaProduction::ColorsAmongControlledPermanents
            | ManaProduction::GraveyardCardColors
            | ManaProduction::ControlledLandManaTypes { .. }
            | ManaProduction::LandManaColors { .. }
            | ManaProduction::BasicLandManaColors
            | ManaProduction::TapLegendaryPermanentColor
            | ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor
            | ManaProduction::SourceColorsWithOtherActivation
            | ManaProduction::SourceColors
            | ManaProduction::ChoiceStat { .. }
            | ManaProduction::SourcePower { .. }
            | ManaProduction::TapSourcePowerChoice { .. }
            | ManaProduction::TapGreatestControlledCreaturePower { .. }
            | ManaProduction::TapChoiceAtCreaturePowerThreshold { .. }
            | ManaProduction::TapManaAtCreaturePowerThreshold { .. }
            | ManaProduction::MonocoloredPermanentColors
            | ManaProduction::CraftMaterialColors
            | ManaProduction::LinkedExileCardColor
            | ManaProduction::Devotion
            | ManaProduction::ColorAmounts(_)
            | ManaProduction::Combination { amount: 0..=5, .. }
            | ManaProduction::DistinctColorPair { .. }
    )
}

/// Whitelist the whole cost. A future additional-cost kind is manual by
/// default, including costs that happen to have a unique eligible object.
pub(super) fn activation(card: Card, index: u16, ability: &ActivatedAbility) -> bool {
    let cost = ability.cost;
    ability.origin == ActivationOrigin::Battlefield
        && (cost.tap || cost.sacrifice || cost.life != 0)
        && cost
            == (ActivationCost {
                tap: cost.tap,
                sacrifice: cost.sacrifice,
                life: cost.life,
                ..ActivationCost::ZERO
            })
        && !ability.has_x_cost()
        && !ability.exhaust
        && !ability.sorcery
        && card.activation_turn_limit(index).is_none()
        && card.activation_put_counter(index).is_none()
        && !ability.targets.has_targets()
        && match ability.program {
            [Instruction::AddMana(output)] => recipe(*output),
            [
                Instruction::SourceCounterCost { .. },
                Instruction::AddManaScaled { .. },
            ] => {
                cost == (ActivationCost {
                    tap: true,
                    ..ActivationCost::ZERO
                }) && ability.variable_counter_mana().is_some()
            }
            [Instruction::ExertCost, Instruction::AddMana(output)] => {
                // Exert adds a future untap obligation, while the current
                // payment projection already accounts for the source tap.
                cost == (ActivationCost {
                    tap: true,
                    ..ActivationCost::ZERO
                }) && recipe(*output)
            }
            _ => false,
        }
}
