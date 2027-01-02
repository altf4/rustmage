//! Exact-source resolving endure choices; the continuation is part of Pending.
use super::*;
use crate::cards::EndureRecipient;

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn create_sized_token(&mut self, player: Player, token: Card, size: u128) {
        self.create_token_with_sampled_base(
            player,
            CopyRecipe::new(token),
            copies::SampledTokenSize::new(size),
        );
    }

    pub(super) fn create_token_with_sampled_base(
        &mut self,
        player: Player,
        recipe: CopyRecipe,
        size: copies::SampledTokenSize,
    ) {
        let recipe = recipe.with_sampled_size(size);
        self.stage_copy_creation(player, recipe, 1);
    }

    /// CR701.63. The enduring permanent's controller makes the choice.
    /// The event or source packet freezes that controller on departure.
    pub(super) fn start_endure(
        &mut self,
        item: &SpellView,
        recipient: EndureRecipient,
        value: AmountValue,
        token: Card,
    ) -> bool {
        let amount = self.item_amount(value, item);
        if amount == 0 {
            return false;
        }
        let uses_sampled_size = !matches!(value, AmountValue::Fixed(_));
        if uses_sampled_size {
            // Validate the sampled statistic before suspending resolution.
            i128::try_from(amount).capacity("token base size exhausted");
        }
        let (source, previous_controller) = match recipient {
            EndureRecipient::Source => {
                let source = item.source.or_rollback("endure requires an object source");
                (source.object, source.facts.controller)
            }
            EndureRecipient::Entering => {
                let event = item
                    .event_object
                    .as_ref()
                    .or_rollback("endure event controller facts");
                let EventObjectFacts::Controller(controller) = event.facts else {
                    unreachable!("endure event controller facts");
                };
                (event.object, controller)
            }
        };
        let live = self.on_battlefield(source.card) && self.object_ref(source.card) == source;
        let player = if live {
            self.state.objects[source.card as usize].controller
        } else {
            previous_controller
        };
        if live && !replacements::counter_kind_prohibited(self, source, CounterKind::PlusOne) {
            self.state.pending = Pending::Endure {
                player,
                source,
                amount,
                token,
                uses_sampled_size,
            };
            return true;
        }
        // A departed source cannot bind a later incarnation. If placement
        // is impossible, create the Spirit without offering a choice.
        self.create_endure_spirit(player, token, amount, uses_sampled_size);
        false
    }

    fn create_endure_spirit(
        &mut self,
        player: Player,
        token: Card,
        amount: u128,
        uses_sampled_size: bool,
    ) {
        if uses_sampled_size {
            self.create_sized_token(player, token, amount);
        } else {
            self.create_tokens(player, token, 1, false);
        }
    }

    pub(super) fn choose_endure(&mut self, put_counters: bool) {
        let Pending::Endure {
            player,
            source,
            amount,
            token,
            uses_sampled_size,
        } = self.state.pending
        else {
            unreachable!()
        };
        // No action other than the actor's choice or concession can interleave
        // while resolution is suspended. The source was validated at creation.
        assert!(self.on_battlefield(source.card) && self.object_ref(source.card) == source);
        if put_counters {
            self.effect_counter_by(
                source.card,
                CounterKind::PlusOne,
                u64::try_from(amount).capacity("endure counter quantity exhausted"),
                player,
                replacements::ResumeMode::Program,
            );
        } else {
            self.create_endure_spirit(player, token, amount, uses_sampled_size);
        }
        self.run_program();
    }
}
