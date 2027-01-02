//! Freeze every original before one simultaneous token-creation action (CR608.2f).
use super::*;
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl Game {
    pub(super) fn capture_graveyard_creature_copy_and_sized_token(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
        sized_token: Card,
    ) {
        let recipes = item.targets.first().and_then(|target| {
            let Target::Card(id) = target.target else {
                return None;
            };
            let object = &self.state.objects[id as usize];
            if !self.same_target_object(*target)
                || object.zone != Zone::Graveyard
                || !object.is_card()
            {
                return None;
            }
            let card = object.card.front_face();
            let copy = CopyRecipe::new(card).with_exceptions(exceptions);
            let copy = if card.transforming_double_face() {
                copy
            } else {
                copy.with_faces(copies::CopyFaces::Single)
            };
            // The original's characteristic-defining abilities still apply
            // here. Later zone moves and entry effects must not resample them.
            let stats = self.characteristic_query().base_stats(id);
            let size =
                copies::SampledTokenSize::signed(stats.power).with_toughness(stats.toughness);
            let companion = item.described_token(sized_token).with_sampled_size(size);
            Some(vec![copy, companion].into())
        });
        self.state.active_resolution_mut().remembered_copy_recipes = recipes;
    }

    pub(super) fn create_remembered_copy_at_index(&mut self, item: &SpellView, index: u16) {
        let recipe = self
            .state
            .active_resolution()
            .remembered_copy_recipes
            .as_ref()
            .and_then(|recipes| recipes.get(usize::from(index)))
            .copied();
        if let Some(recipe) = recipe {
            self.stage_copy_creation(item.controller, recipe, 1);
        }
    }

    pub(super) fn create_remembered_copies(
        &mut self,
        item: &SpellView,
        cleanup: Option<(Keywords, temporary_tokens::TokenCleanup)>,
    ) {
        self.stage_remembered_copies(item, || {
            cleanup.map_or(
                replacements::TokenCompletion::None,
                |(keywords, cleanup)| {
                    replacements::TokenCompletion::TemporaryTokens(Box::new(
                        temporary_tokens::TokenInstructions {
                            item: item.clone(),
                            keywords,
                            permanent_keywords: true,
                            death_trigger: None,
                            post_entry_counters_from_source: None,
                            attack: temporary_tokens::TokenAttack::None,
                            cleanup,
                        },
                    ))
                },
            )
        });
    }

    pub(super) fn create_remembered_copies_with_keywords(
        &mut self,
        item: &SpellView,
        keywords: Keywords,
    ) {
        let source = item.source.or_rollback("copy keyword effect source").object;
        self.stage_remembered_copies(item, || replacements::TokenCompletion::Keywords {
            source,
            keywords,
        });
    }

    fn stage_remembered_copies(
        &mut self,
        item: &SpellView,
        completion: impl FnOnce() -> replacements::TokenCompletion,
    ) {
        if let Some(recipes) = self
            .state
            .active_resolution_mut()
            .remembered_copy_recipes
            .take()
        {
            self.stage_copy_recipes_with_completion(
                item.controller,
                recipes.into_iter().collect(),
                1,
                false,
                completion(),
            );
        }
    }

    pub(super) fn exile_graveyard_target_copy_next_end_step(
        &mut self,
        item: &SpellView,
        keywords: Keywords,
        cleanup: temporary_tokens::TokenCleanup,
    ) {
        let Some((id, card)) = item.targets.iter().find_map(|bound| {
            let Target::Card(id) = bound.target else {
                return None;
            };
            let object = self.state.objects.get(id as usize)?;
            (self.same_target_object(*bound) && object.zone == Zone::Graveyard && object.is_card())
                .then_some((id, object.card.front_face()))
        }) else {
            return;
        };
        let event = self.move_object(id, Zone::Exile);
        let exiled = event.moved
            && event.was_card
            && event.destination == Zone::Exile
            && self.object_ref(id) == event.after;
        if cleanup == temporary_tokens::TokenCleanup::NextEndStepSacrifice && !exiled {
            return;
        }
        // A separate copy instruction can use the chosen card's last-known
        // characteristics even if a replacement modified the exile (CR 608.2h).
        self.stage_copy_recipes_with_completion(
            item.controller,
            vec![CopyRecipe::new(card)],
            1,
            false,
            replacements::TokenCompletion::TemporaryTokens(Box::new(
                temporary_tokens::TokenInstructions {
                    item: item.clone(),
                    keywords,
                    permanent_keywords: true,
                    death_trigger: None,
                    post_entry_counters_from_source: None,
                    attack: temporary_tokens::TokenAttack::None,
                    cleanup,
                },
            )),
        );
    }

    pub(super) fn exile_graveyard_targets_copy_until_own_end_step(&mut self, item: &SpellView) {
        let targets: Vec<_> = item
            .targets
            .iter()
            .filter_map(|bound| {
                let Target::Card(id) = bound.target else {
                    return None;
                };
                (self.same_target_object(*bound)
                    && self.state.objects[id as usize].zone == Zone::Graveyard)
                    .then_some(id)
            })
            .collect();
        if targets.is_empty() {
            return;
        }
        let events = self.move_objects_raw(&targets, Zone::Exile);
        let recipes = events
            .iter()
            .filter(|event| event.moved && event.was_card && event.destination == Zone::Exile)
            .flat_map(ZoneChange::objects_after)
            .filter(|&object| {
                let exiled = &self.state.objects[object.card as usize];
                exiled.zone == Zone::Exile
                    && self.object_ref(object.card) == object
                    && exiled.is_card()
                    && exiled.card.is_creature()
                    && !self.exiled_face_down(object)
            })
            .map(|object| {
                CopyRecipe::new(self.state.objects[object.card as usize].card.front_face())
            })
            .collect();
        self.finish_zone_events(&events, &[]);
        self.stage_copy_recipes_until_own_end_step(item, recipes);
    }

    pub(super) fn exile_graveyard_targets_copy_as_zombies(
        &mut self,
        item: &SpellView,
        require_exile: bool,
    ) {
        let targets: Vec<_> = item
            .targets
            .iter()
            .filter_map(|bound| {
                let object = bound.object?;
                let before = &self.state.objects[object.card as usize];
                (self.same_target_object(*bound)
                    && before.zone == Zone::Graveyard
                    && before.is_card())
                .then_some((object.card, before.card))
            })
            .collect();
        let ids: Vec<_> = targets.iter().map(|&(id, _)| id).collect();
        if ids.is_empty() {
            return;
        }
        let events = self.move_objects_raw(&ids, Zone::Exile);
        let recipes = if require_exile {
            events
                .iter()
                .filter(|event| event.moved && event.was_card && event.destination == Zone::Exile)
                .flat_map(ZoneChange::objects_after)
                .filter(|&object| self.is_exact_face_up_exile_card(object))
                .map(|object| {
                    CopyRecipe::black_zombie_from_card(
                        self.state.objects[object.card as usize].card,
                    )
                })
                .collect()
        } else {
            // The independent copy instruction still uses each legal target's
            // earlier printed characteristics if its exile is prevented or replaced.
            targets
                .into_iter()
                .map(|(_, card)| CopyRecipe::black_zombie_from_card(card))
                .collect()
        };
        self.finish_zone_events(&events, &[]);
        self.stage_copy_recipes(item.controller, recipes, 1, false);
    }

    pub(super) fn copy_each_target(&mut self, item: &SpellView, amount: u128) {
        let recipes = item
            .targets
            .iter()
            .filter_map(|bound| {
                let Target::Card(id) = bound.target else {
                    return None;
                };
                let object = bound.object?;
                (self.on_battlefield(id) && self.object_ref(id) == object)
                    .then(|| self.copiable_recipe(object))
            })
            .collect();
        self.stage_copy_recipes(item.controller, recipes, amount, false);
    }

    pub(super) fn copy_each_target_temporary(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
        keywords: Keywords,
        exile_ability: u16,
    ) {
        let recipes = item
            .targets
            .iter()
            .filter_map(|bound| {
                let Target::Card(id) = bound.target else {
                    return None;
                };
                let object = bound.object?;
                (self.on_battlefield(id) && self.object_ref(id) == object)
                    .then(|| self.copiable_recipe(object).with_exceptions(exceptions))
            })
            .collect();
        self.stage_copy_recipes_with_completion(
            item.controller,
            recipes,
            1,
            false,
            replacements::TokenCompletion::TemporaryTokens(Box::new(
                temporary_tokens::TokenInstructions {
                    item: item.clone(),
                    keywords,
                    permanent_keywords: true,
                    death_trigger: None,
                    post_entry_counters_from_source: None,
                    attack: temporary_tokens::TokenAttack::None,
                    cleanup: temporary_tokens::TokenCleanup::NextEndStepExile {
                        ability: exile_ability,
                    },
                },
            )),
        );
    }

    pub(super) fn copy_other_controlled_nonlands(&mut self, item: &SpellView) {
        let source = item.source.map(|source| source.object);
        let recipes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                let reference = self.object_ref(id);
                (object.zone == Zone::Battlefield
                    && object.controller == item.controller
                    && Some(reference) != source
                    && self.current_kinds(id) & 2 == 0)
                    .then(|| self.copiable_recipe(reference))
            })
            .collect();
        self.stage_copy_recipes(item.controller, recipes, 1, false);
    }
    /// Freeze all originals before one simultaneous token creation event.
    pub(super) fn copy_target_players_creatures_with_conditional_sacrifice(
        &mut self,
        item: &SpellView,
    ) {
        self.copy_target_players_creatures_with_exceptions(
            item,
            CopyExceptions {
                conditional_sacrifice_abilities: 1,
                ..CopyExceptions::NONE
            },
        );
    }
    pub(super) fn copy_target_players_creatures_with_exceptions(
        &mut self,
        item: &SpellView,
        exceptions: CopyExceptions,
    ) {
        let Some(player) = item.targets.iter().find_map(|bound| match bound.target {
            Target::Player(player) => Some(player),
            _ => None,
        }) else {
            return;
        };
        let recipes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                if object.zone != Zone::Battlefield
                    || object.controller != player
                    || !self.is_creature(id)
                {
                    return None;
                }
                Some(
                    self.copiable_recipe(self.object_ref(id))
                        .with_exceptions(exceptions),
                )
            })
            .collect();
        self.stage_copy_recipes(item.controller, recipes, 1, false);
    }
    pub(super) fn copy_controlled_nontoken_creatures_nonlegendary(&mut self, player: Player) {
        let recipes = self
            .state
            .objects
            .iter()
            .enumerate()
            .filter_map(|(id, object)| {
                let id = id as CardId;
                if object.zone != Zone::Battlefield
                    || object.controller != player
                    || object.is_token()
                    || !self.is_creature(id)
                {
                    return None;
                }
                let mut recipe = self.copiable_recipe(self.object_ref(id));
                recipe.overrides = Some(CopyOverrides {
                    legendary: Some(false),
                    ..recipe.overrides.unwrap_or(CopyOverrides::NONE)
                });
                Some(recipe)
            })
            .collect();
        self.stage_copy_recipes(player, recipes, 1, false);
    }
}
