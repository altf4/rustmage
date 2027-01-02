//! Compile-time review of the records that span a choice. These are field
//! names only. Nothing here copies a value from the host into a simulation.
//! A new field must be classified before the decision audit builds. For any
//! new checkpoint, check stream switching on success, cancel and replay.
use super::*;

// Frozen zone transactions re-execute their earlier chance first. Other
// restorable states switch immediately. All remaining values, including
// hidden information, are computed by playing the proposed history.
macro_rules! check_record {
    ($record:path, switch [$($switch:ident),*], replay [$($field:ident),*]) => {
        const _: fn(&$record) = |record| {
            let $record { $($switch: _,)* $($field: _,)* } = record;
        };
    };
}

// Extra turns are inserted from a committed effect. Taking or replacing a
// turn, including one decision within a run, replays the remaining count.
check_record!(TurnScheduleView, switch [], replay [pending, current, normal_successor]);
check_record!(ExtraTurnView, switch [], replay [
    player, count, power_up_prohibited, damage_prevention_prohibited, end_trigger
]);

// The cost is locked before mana abilities. Replay each return from the declaration.
check_record!(
    combat_restrictions::CombatPayment,
    switch [],
    replay [player, generic, declaration, return_enchantments]
);

// Resolving the earlier effect reconstructs combat_rules, including extra_blocks
// (exact incarnation and cumulative permission through cleanup), frozen power
// ceilings, live toughness checks, exact pair exclusions and player-wide unblockability. CastInfo's chosen creature
// type is reconstructed by the corresponding declaration, including on spell copies.
check_record!(
    State,
    switch [rng, search_chance, cast_rollback, entry_batch, transform_choices, zone_rules],
    replay [
        outside_game, library_top, emerge_caster, paradigm, linked_choices, combat_rules, combat_payment,
        attack_enlist, attack_exert, ending_turn, turn_skips, untap_skips, player_control, turn_schedule, day_night,
        previous_turn_casts,
        dungeons, bound_sources, mana_lots, controls, temporary_controls, casting_prohibited,
        noncreature_casting_prohibited, spell_allowance_until_cleanup, damage_prevention_prohibited,
        temporary_abilities, adapt_counter_overrides, self_granted_abilities, suspected,
        solved_cases, death_exile_replacements, roles, hand_size, replacements,
        activation_payment, delayed_sacrifices, delayed_returns, earthbend_returns, mobilize,
        exertions, saddle_history, saddle_payment, crew, objects, named_counters,
        battle_protectors, battle_combat_types, combat_defender_types, permanent_damage_history,
        excess_damage_controllers, turn_event_history, tap_history, counter_placement_history,
        first_counter_kind_events, cast_entry_counters, entry_values, noted_life,
        entered_this_turn, entered_creature_types, creature_entry_history, power_up_uses,
        copy_recipes, temporary_copies, copy_grant_origins, graveyard_entries, mayhem_discards,
        battlefield_graveyard_entries, combat_graveyard_entries, nightmare_cull, stack_copy_data, delayed_artifact_copies,
        delayed_attack_this_turn, declared_attack_history, delayed_target_events,
        delayed_opponent_attack_until_next_turn, delayed_main_mana, delayed_upkeep_tokens,
        modal_history, cycling_history, face_changes, room_state, ability_resolutions,
        activation_ordinals, attacked_this_turn, cards_exiled_this_turn, void_active_this_turn,
        creatures_died_this_turn, nontoken_creatures_died_this_turn,
        non_zombie_creature_died_this_turn, free_tokens, static_sources, token_replacement_sources, cast_sources,
        expend_sources, bend_sources, activation_observers, attack_sources, tap_sources,
        damage_sources, discard_sources, draw_sources, cleanup_discards, triggered_this_turn,
        counted_resolutions, creature_type_casts, step_sources, life_sources, scry_sources, renown_sources,
        investigate_sources,
        entry_observers,
        counter_sources, death_sources, ability_target_sources, attachment_sources, exile_links,
        exile_permissions, hand_play_bans, borrowed_links, graveyard_borrowing, borrowed_slots,
        borrowed_uses, granted_exhaust_uses, used_free_hand_permissions,
        graveyard_cast_permissions, embalm_abilities, turn_cast_grants, uncounterable_spell_ids,
        graveyard_type_uses, source_play_uses, outside_play, exiled_copy_grants,
        resolution_free_casts, suspend, miracle, preparations, adventures, plot, warp,
        known_hand, zone_reveals, explore_data, last_dice_roll, copied_trigger_groups, manifest,
        evidence_data, library_movements, players, active, priority, starting, turn,
        step, pending, sba_batch, mulligan_round, stack, resolving, announcing,
        mana_announcement_stack, payment_sequence, last_attempt_outcome, pending_triggers, trigger_multiplicity, ordering_triggers,
        next_stack_id, passes, land_played, continuous_land_plays_used, attack_declared,
        attackers, blocking, blocks, selected_attackers, selected_blocks, hits, damage_choices,
        first_strikers, outcome
    ]
);

check_record!(
    PlaneswalkerAttackRequirementView,
    switch [],
    replay [attacker, defender, next_controller_turn, first_declaration_reached]
);

// Replaying the grant fixes its donor and initial controller, and replaying
// subsequent control, departure or phasing events expires it irreversibly.
check_record!(
    self_granted::Row,
    switch [],
    replay [
        recipient, granting_card, kind, timestamp, effect_timestamp, expires_turn,
        expires_at_next_turn_of, source_control
    ]
);

// The turn history reconstructs all candidates, the cap and selected permanents.
check_record!(
    untap_rules::UntapStepChoice,
    switch [],
    replay [remaining, declined, limit]
);
check_record!(
    untap_rules::UntapStepSelection,
    switch [],
    replay [candidates, selected, limit]
);

// The selected loyalty source remains owned until the other Crew costs commit.
check_record!(
    crew::CrewPayment,
    switch [],
    replay [loyalty, source, actor, minimum, selected, complete]
);

// Public turn receipts are reconstructed by the actual events. Pirate hits
// preserve their exact source identity and recipient through the turn.
check_record!(
    turn_facts::TurnEventHistory,
    switch [],
    replay [
        previous_creature_entries, zone_changes, damage_sources, damage_to_players, pirate_combat_damage,
        noncombat_damage_received, activated_permanents, repeated_loyalty, cast_names, declared_blockers,
        combat_blockers, combat_block_pairs, combat_block_start,
        zombie_block_opponents,
        plus_one_counter_recipients, plus_one_counters_put_on_controlled_creatures
    ]
);

check_record!(
    turn_facts::ZoneChangeTurnHistory,
    switch [],
    replay [
        creature_card_arrivals, land_cards_entered_graveyard, artifact_permanent_arrivals,
        artifact_sacrifices, clue_sacrifices, permanent_put_into_graveyard, owned_permanent_graveyard_types,
        controlled_nontoken_creature_deaths, controlled_non_skeleton_creature_died, death_names, artifact_entries,
        planeswalker_entered, removed_named_counters, graveyard_permanent_named_counters
    ]
);

// A pending ability reconstructs the source's last exact combat relation
// from the public declaration and the source's own departure.
check_record!(
    TargetingLki,
    switch [],
    replay [source_details, source_combat_opponents, target_types]
);

check_record!(
    SourceCombatOpponent,
    switch [],
    replay [reference, blocking]
);

// Draw replacements are rebuilt from the proposed library and ordered draw choices.
check_record!(
    miracle::MiracleState,
    switch [],
    replay [
        look, choice, draw_order, remaining_choices, after_reveal, draws, cycling_cast,
        protection, exile_replacements
    ]
);

check_record!(
    miracle::DrawOrder,
    switch [],
    replay [request, additional, doublers, empty_hand, redirects, substitutions, skip_empty, win_empty]
);

check_record!(
    miracle::DrawRequest,
    switch [],
    replay [player, original_player, amount, batch_checked, applied, cycled, followup]
);

check_record!(miracle::DrawLook, switch [], replay [player, cards]);

// Public pile choices are replayed before random cards are sampled at payment.
check_record!(processor::Selection, switch [], replay [amount, picked, continuation]);

check_record!(
    programs::LibraryChoice,
    switch [],
    replay [operation, increase, remaining, top, bottom, graveyard]
);

check_record!(programs::SurveilIncrease, switch [], replay [look, offers]);

check_record!(
    simultaneous_scry::SimultaneousScry,
    switch [],
    replay [accepted, looked, destinations]
);

check_record!(
    DamageChoice,
    switch [],
    replay [
        source, defender, recipients, next_recipient, remaining, reserved, trample,
        tracks_other_damage, prior_blockers_lethal, as_unblocked_available
    ]
);

check_record!(
    DamageRecipient,
    switch [],
    replay [card, lethal, minimum]
);

check_record!(
    cast_rollback::CastRollback,
    switch [before, replay, capture],
    replay [
        player, spell, foreign_choice, bytes, events, public_hand_cards, obscured_hand_cards,
        public_face_down, obscured_face_down
    ]
);

check_record!(
    cast_mana_recording::ManaCapture,
    switch [before],
    replay [
        before_bytes, event, produced
    ]
);

check_record!(
    cast_rollback_mana::ManaReplay,
    switch [current],
    replay [
        current_bytes, index, active
    ]
);

check_record!(
    cast_rollback_mana::ManaEvent,
    switch [],
    replay [
        id, actor, kind, artifact_activation, production, tap_bonus, tap_bonus_lots, recolor,
        time_removal, sacrifice_followup, damage, quality, spent_lots, counter_costs, counter_effect, entries,
        life_payments, life_gains, gain_followup, shuffles, moves, allocations, triggers,
        delayed_stack_triggers, irreversible
    ]
);

check_record!(
    cast_rollback_mana::LifeGainReceipt,
    switch [],
    replay [player, base, plan]
);

check_record!(
    DamageResults,
    switch [],
    replay [gains, cause_spell_colors, excess_recipients, excess_damage_controllers]
);

check_record!(
    life_gain::DamageLifelink,
    switch [],
    replay [event, result, applied]
);

check_record!(
    cast_rollback_mana::ActiveManaReplay,
    switch [],
    replay [
        counter_costs, entries, life_payments, life_gains, entries_seen, shuffles, moves,
        allocations, failed
    ]
);

// Replaying entry moves reconstructs the prospective controller and its once-only replacement.
check_record!(
    entries::EntryBatch,
    switch [atomic_cost, resume_entry],
    replay [
        frozen, temporary_copy, completion, captures_result, copying, offer, discard_context, moves, choices,
        next, counter_next, entry_bonuses_ready, counter_order, timestamp_order,
        timestamps_ready, resume, shuffle_after, replacement_resume, tap_events, tap_next, keyword_choices
    ]
);

// Accepted library placements and their private order are reconstructed from
// the recipient's decisions before the discard context resumes.
check_record!(
    discard_events::DiscardContext,
    switch [],
    replay [cause, sources, cycled, cycling_x, shuffles, library_top_order, after]
);

// The copy blueprint and in-flight characteristics are reconstructed from
// the chosen donor and current layer state before committing the entry batch.
// Delve receipts replay from actual exiles in CastInfo, travel through the
// corresponding entry, then persist only in that object's IncarnationHistory.
check_record!(
    entries::EntryMove,
    switch [],
    replay [
        token_creation, embalmed, establishes_day, entry_emblem, exile_preparation, devour_preparation,
        riot, unleash, tribute, copy_preparation, delayed_return_exile, exile_on_exit,
        attach_to_controlled_creature, uses_next_enchantment_creature_counters, choice,
        attachment_copy, gift, before, zone_plan, source_before, meld, craft_materials,
        face_down, controller, opponent_controller_replaced, loses_printed_entry_abilities,
        battle_protector, destination, tapped, attachment, specified_attachment,
        player_attachment, role_after, suspect_after, life_bonus, effect_counter,
        effect_counter_kinds, type_entry_counters, effect_counters, post_entry_counters,
        keywords_after, keywords_after_permanent, attack_trigger_after, equipment_after,
        blank_with_haste_after, attach_equipment_to, return_modification, ghost_vacuum_after,
        food_return, artifact_return, animation, enchantment_return, returned_aura, attacking, blocking,
        sneak_paid, choose_attacking_defender, attacking_only_opponent_or_planeswalker,
        attacking_entry_creature, skipped, reveal_hand, exile_free_until_end, public_origin,
        played_land, life_paid, early_entry_choice, entry_replacement_selected, offspring_paid,
        cast_payment, phyrexian_life, evoked, spectacle, surged, cast_for_impending, linked_cast_exile,
        cast_event, cast_with_revealed_or_controlled_subtype, convokers,
        cast_added_creature_types, cast_origin, warp_controller,
        blitz_paid, dash_paid, delved_keywords, kicker_count, bargained, x, evidence_collected, counters
    ]
);

check_record!(
    entries::AtomicCostCheckpoint,
    switch [before],
    replay [
        bytes, failure_pc, components
    ]
);

check_record!(
    faces::TransformBatch,
    switch [resume],
    replay [
        choices, objects, watch, previous, day_changed
    ]
);

check_record!(faces::TransformedPermanent, switch [], replay [object, attachments]);

check_record!(
    zone_replacements::ZoneState,
    switch [choice],
    replay [
        dream_exiles, replay, exile_on_exit, graveyard_exile_spells,
        graveyard_bottom_spells, plot_spells, spell_resolution_returns
    ]
);

check_record!(zone_replacements::Choice, switch[base], replay[request]);
check_record!(zone_replacements::Replay, switch[base], replay[next]);

check_record!(
    replacements::ReplacementState,
    switch [],
    replay [work, active, attachment, resume, mode]
);

// Pair new domains with a raw probe in Trial::raw if an indexed menu cannot
// enumerate all legal actions. Both projection and replay must see the domain.
check_record!(
    LegalActionSpace,
    switch [],
    replay [
        choices, manual_actions, target_amount, counter_removal, player_counter_removal, source_counter_choice, player_counter_choice, mana_lot_spend,
        mana_payment, special_mana_payments, mana_split, mana_combination, x_choice, damage_assignment
    ]
);

check_record!(
    zone_replacements::Base,
    switch [state, stream_changes],
    replay [
        bytes, actor, action, picks
    ]
);

check_record!(
    ExilePlayPermission,
    switch [],
    replay [
        object, player, source, expiry, spend_any_mana, spend_any_color, cast_only, land_only,
        exile_on_graveyard, bottom_on_graveyard, life_instead_of_mana, without_paying_mana_cost,
        free_cast_noncreature_only, free_cast_subtype, airbend, waterbend, requires_subtype, provider_kinds, spell_color_count,
        spell_color, spell_kinds, play_surcharge
    ]
);

check_record!(
    turn_cast_grants::PlayerTurnCastGrants,
    switch [],
    replay [ordinary, colored, kinds, next_subtypes, flash_subtypes]
);

check_record!(
    PlayerCastGrantsView,
    switch [],
    replay [
        artifact_generic_reduction, generic_cost_increase, next_spell_generic_reduction,
        next_instant_sorcery_generic_reduction, face_down_generic_reduction,
        next_red_or_green_creature_free, next_free_creature_color_sets,
        free_hand_cast, next_spell_uncounterable,
        controlled_spells_uncounterable, cast_spell_uncounterable_kinds, sorcery_flash,
        next_sorcery_flash, next_uncounterable_creature_flash_counters,
        flash_until_cleanup, flash_until_next_turn, spell_kinds_prohibited_until_end_of_next_turn,
        spell_kinds_prohibited_this_turn,
        noncreature_prohibited_players_until_next_turn,
        own_spell_kinds_prohibited_next_turn, own_spell_kinds_prohibited_this_turn,
        next_noncreature_artifact_affinity, next_hand_instant_sorcery_return,
        graveyard_spells_and_exile_cards, controlled_planeswalker_loyalty_twice,
        additional_planeswalker_loyalty_uses
    ]
);

check_record!(
    PlayerState,
    switch [],
    replay [
        commander, turns_started, has_begun_extra_turn_this_game, enduring_story, citys_blessing,
        cannot_gain_life_for_game, cannot_gain_life_until_cleanup, speed,
        speed_triggered_this_turn, turn_facts, hexproof_until_end_turn, hexproof_colors_until_end_turn, ignore_opposing_player_and_creature_hexproof,
        token_creation_attempted_this_turn, mountain_mana_bonus, jace_loyalty_anytime,
        planeswalker_loyalty_prohibited, library_top_life_play, library_top_play,
        opposing_library_top_play, exile_opposing_creature_deaths, no_maximum_hand_size,
        extra_land_plays_remaining, extra_land_plays_granted,
        nonland_permanents_entered_this_turn, lands_entered_this_turn,
        mount_or_vehicle_entries_this_turn, spells_cast_this_turn, dilemmas_faced_this_turn,
        has_cast_spell_this_game, approach_casts, spell_mana_spent_this_turn, instant_sorcery_cast_this_turn,
        multicolored_cast_count, creature_spells_cast_this_turn, equip_activated_this_turn,
        cards_drawn_this_turn, scried_or_surveilled_this_turn, surveilled_this_turn, committed_crime_this_turn,
        loyalty_ability_activated_this_turn, planeswalker_loyalty_activated_this_turn,
        legend_rule_ignored_this_turn,
        damage_received_this_turn, noncombat_damage_last_turn,
        combat_damage_since_last_own_turn, noncombat_damage_dealt_by_color_this_turn,
        drew_in_own_draw_step, cards_discarded_this_turn, permanents_sacrificed_this_turn,
        cards_library_to_graveyard_this_turn, descended_this_turn,
        cards_left_graveyard_this_turn, cards_entered_graveyard_this_turn, food_sacrificed_this_turn,
        controlled_creature_died_this_turn, controlled_creatures_died_this_turn,
        controlled_creature_departures_this_turn, controlled_creatures_exiled_this_turn,
        life_gain_events_this_turn, life_gained_this_turn, life_lost_this_turn, lost_life_last_turn,
        attacked_this_turn, greatest_declared_attack_power_this_turn, life, poison_counters,
        poison_counters_prohibited_until_cleanup, other_player_counters, mana, library,
        mulligans, kept, attempted_empty_draw, combat_red_mana
    ]
);

// Each requirement and each declaration is rebuilt by resolving spells and
// submitting combat choices. None holds random state or an owned checkpoint.
check_record!(
    combat_allocations::CombatRulesState,
    switch [],
    replay [
        after_combat, in_inserted_upkeep, land_creature_attackers_only, after_main,
        inserted_phases, end_steps, turn_callbacks, attack_without_defender,
        begin_combat_this_turn, scheduled_combat_triggers, unfilled_blocks, extra_blocks,
        must_be_blocked, all_blockers_required, creature_requirements, blocker_power_limits,
        blocker_power_ceilings, blocker_color_prohibitions, blocker_subtype_prohibitions,
        blocker_keyword_requirements, blocker_restrictions, controlled_creatures_unblockable,
        sneak_entries, must_attack_this_combat, cannot_attack_this_combat, cannot_block_this_combat,
        no_combat_damage_assignment, must_attack_next_combat,
        planeswalker_attack_requirements, require_all_attack_until_next_turn,
        require_opposing_attack_until_next_turn, require_attack_until_cleanup,
        opposing_block_choices, attack_taxes_until_next_turn, player_attack_prohibitions,
        cannot_attack_this_turn, cannot_block_this_turn, blocker_power_ceiling_by_controller_this_turn,
        nonflying_cannot_block_this_turn, nonflying_block_prohibited_by_controller,
        blocker_colors_prohibited_this_turn,
        monocolored_cannot_block_this_turn, greater_toughness_cannot_block_this_turn,
        blocker_subtypes_prohibited_this_turn, blocker_keywords_prohibited_this_turn,
        damaged_players, player_damage_this_turn
    ]
);
check_record!(
    mana_lots::SpellManaProvenance,
    switch [],
    replay [sources, creature_mana_spent, snow_mana_spent, snow_colors, convokers, delved_keywords]
);

check_record!(
    Object,
    switch [],
    replay [
        card, copy_kind, owner, controller, zone, generation, phased_out_under,
        phased_out_indirectly, tapped, summoning_sick, flashback, entered_from_cast_spell,
        entered_kicked,
        cast_marker, damage, damaged_this_turn, damage_dealt_this_turn,
        targeted_this_turn_by, exerted_this_turn,
        incarnation_history,
        deathtouch_since_sba, growth, gained_keywords, text_changes, counters, used_abilities, loyalty_usage,
        class_level, attached_to, attached_to_player
    ]
);

// Resolved effects rebuild their indexed exact recipients in the reconstructed game.
check_record!(
    roles::RoleState,
    switch [],
    replay [
        clock, deferred_timestamps, toughness_combat_damage, land_entry_tap_sources,
        next_enchantment_creature_entry_counters, next_entry_copies,
        creature_flash_and_entry_counters, creature_entry_counters_this_turn,
        prohibit_opponent_nonhand_casts, uncast_creature_entry_exile, uncast_creature_token_entry_exile,
        opposing_noncreature_tax_until_next_turn,
        prohibited_opponent_cast_values, opponent_spell_targeting_colors_this_turn,
        prohibited_opponent_cast_names, owner_cast_prohibitions, attached,
        attachment_origins, delved_keywords, base_stats, until_next_turn_stats, power_toughness_switches,
        live_static, stat_subjects, ability_timestamps, creature_types, basic_land_types,
        animations, returned_auras, attachment_copy_recipes, keyword_effects, source_linked_effects, counter_prohibitions, phase_in_holds,
        next_controller_untap_locks, next_players_untap_locks, next_untap_kind_locks, exile_grant_cast_history,
        resolved_ability_modifications, ability_removal_sources, characteristic_sources,
        control_change_sources, spell_counter_sources, fight_sources, melded_permanents, merge_departure_orders, merged,
        merge_activations, meld_departure_orders, harnessed, regeneration_shields,
        regeneration_prohibited_this_turn, source_prevention, damage_life_floors,
        player_damage_shields, creature_damage_shields, prevention_damage_shields, nonhuman_source_damage_shields, damage_doublers, controlled_damage_doublers,
        creature_damage_redirections, token_doublers, token_redirections, noncombat_damage_increases,
        color_damage_increases,
        player_or_battle_damage_increases, creature_counter_increases, permanent_counter_increases,
        chosen_creature_links
    ]
);

// Replaying mutation placement and concealment restores both the active
// components and the private recipe for a later turn-up of the whole merge.
check_record!(
    mutate::MergedPermanent,
    switch [],
    replay [object, original_kind, anchor_recipe, masked_recipe, covered, components]
);
check_record!(temporary_copy::Layer, switch [], replay [value, covered, used_abilities]);

// The exact damage index is reconstructed when shields are granted, followed
// through permanent spell entry, and removed on consumption or expiry.
check_record!(
    source_prevention::SourcePreventionState,
    switch [],
    replay [choice, shields]
);
check_record!(
    source_prevention::SourceShields,
    switch [],
    replay [by_id, by_hit]
);

// The source and recipient indexes describe the same played counter prohibition.
check_record!(
    source_linked_effects::CounterProhibitions,
    switch [],
    replay [permanents, players, recipients]
);

// Replaying departure captures the owner before an object's slot can be reused.
check_record!(SourceTargetLki, switch [], replay [owner, controller, kinds, colors]);

check_record!(
    TriggerSourceMoveView,
    switch [],
    replay [before, owner, after, origin, destination, melded_after, merged_after]
);

check_record!(
    SpellView,
    switch [],
    replay [
        source, source_less_rule, additional_triggers, loyalty_counters_paid,
        mana_activation_life_increase, source_counter_payment, exiled_symbol_cards,
        craft_materials, paid_additional_cost, exiled_trigger_cards, proposed_play_links,
        target_controller_lki, targeting_lki, target_type_slots, gift, reflexive_subject,
        source_move, borrowed_slot, acquired_link_cohort, self_granted_activation, crew,
        cast_event, cast_creature_subjects, copy_event, source_copy_recipe,
        source_ability_origin, backup, captured_artifact_copy, target_allocations,
        announced_division, mana_copy_sources, mana_provenance, activation_mana_payment,
        activation_began_as_artifact, is_copy, ninjutsu_defender, delayed_sacrifice,
        delayed_warp_exile, return_link, x, loyalty_x, modal_choice_limit,
        reflexive_target_limit, attachment_trigger, acquired_trigger_definition, cast,
        entering_object, entry_kicker_count, entry_spectacle, entering_explorer, evidence_collected, id, kind,
        source_transform, split_second, source_keywords, source_tapped, mana_tap_bonus,
        source_attachment, source_attached_player, damage_event, damage_received,
        creature_combat_event, discard_event, draw_event, life_event, scried_to_bottom,
        dice_event, event_player, counter_placement, source_counter_lki, source_quantity_lki,
        event_object, manifest_event, sacrificed_toughness, sacrificed_mana_value,
        sacrificed_power, related_stack, targets, mode, controller
    ]
);

check_record!(
    zone_search::ZoneSearch,
    switch [],
    replay [player, source, filter, x, maximum_mana_value, counter, haste,
        zones, exile, selected, to_hand, may_decline_zones, outside]
);

check_record!(
    ReturnLinkView,
    switch [],
    replay [private, exile_after, to_owner_hand, additional_returning, object, zone, controller, counter, tapped]
);

check_record!(
    SourceQuantityView,
    switch [],
    replay [mutations, noted_life, power, colors, toughness, chosen_creature_type,
        equipment_count, aura_or_equipment_count, attached_equipment, creature_comparison, explorer,
        source_control_lost, source_presence_lost, source_tap_duration_ended]
);

check_record!(
    stack_copies::CopyState,
    switch [],
    replay [delayed, retarget, cohort]
);

check_record!(
    stack_copies::Retarget,
    switch [],
    replay [item, template, remaining, victim, required_target, keywords]
);

check_record!(
    programs::RememberedDamage,
    switch [],
    replay [permanents, record, missing_colors, players, amount]
);

check_record!(
    counter_removal::DistributedCounterRemoval,
    switch [],
    replay [kind, recipient, selected, movement]
);

check_record!(
    counter_removal::DistributedCounterMove,
    switch [],
    replay [destination, remaining]
);

check_record!(
    TargetPlayerCounterRemovalView,
    switch [],
    replay [target, maximum, selected]
);

check_record!(
    TurnCallbackView,
    switch [],
    replay [event, once, names, expiry, item]
);

check_record!(
    programs::ResolutionFacts,
    switch [],
    replay [
        card_type, targets, copy_targets, damage, excess, creature_destruction_power, revealed_library_batch,
        revealed_creature_stats,
        revealed_library_life, remembered_controller_counts, removed_counter_amount, sacrificed_card_types,
        remembered_counter_distribution, resolution_x, resolution_discard_mana_value, die_roll
    ]
);

check_record!(
    programs::TargetFacts,
    switch [],
    replay [object, group, controller, owner, mana_value, attacking, damaged, legendary, kinds, power]
);

check_record!(
    library_life::RevealedLibraryLife,
    switch [],
    replay [remaining, current, paid, life]
);

check_record!(
    combat_allocations::ExcessDamage,
    switch [],
    replay [source, target, lethal, dealt]
);

check_record!(programs::CreatureDestructionPower, switch [], replay [player, cohort]);

check_record!(
    programs::Resolution,
    switch [],
    replay [
        pending_assimilated_form, power_difference, chosen_color, chosen_card_name,
        chosen_creature_type, target_counter_removal, linked_copy, blight_copy, cascade, facts,
        exile_continuation, exiled_type_replacements, repeated_instruction_remaining, investigate, connive,
        proliferate, explore, manifest_sequence, evidence, item, mana_payment, forage,
        repeated_life_choice, target_library, program, pc, target_group,
        original_single_spell_card_target, moved_count, paid_player_counters, exiled_library_land,
        exiled_library_nonland, remembered_draws, remembered_objects, remembered_resolution_casts, linked_owner_casts,
        remembered_copy_recipes,
        sacrificed_power, sacrificed_mana_value, discard_after, optional_wheel, color_sequence,
        discards, selected_discards, milled, discarded_card, discarded_kinds, milled_selection,
        library, simultaneous_scry, selection, return_attachment, search, library_search_window,
        deferred_search_shuffle, search_result, exile_name_search, optional_searches, choice
    ]
);

check_record!(stats::SparseSources, switch [], replay [rows]);
check_record!(investigate::InvestigationSequence, switch [], replay [recipients, remaining]);

// Replaying the resolving instruction freezes its exact recipient cohort.
check_record!(
    effect_choices::EffectChoice,
    switch [],
    replay [
        variable_discard, discarded, kind, filter, amount, source, required, selected,
        frozen_candidates, exile_search, skip_to, greatest_value, negative_power_totals, discard_mana_value_life,
        hand_defender, entry_life_bonus, hand_entry_filter, equipment_recipient, blight_copy_attacking
    ]
);

const _: fn(&effect_choices::ExileNameSearch) = |search| match search {
    effect_choices::ExileNameSearch::ExileMatches {
        owner: _,
        name: _,
        remember_exiles: _,
        draw_for_hand: _,
    }
    | effect_choices::ExileNameSearch::RegisteredMatch {
        owner: _,
        name: _,
        minimum_graveyard_types: _,
    }
    | effect_choices::ExileNameSearch::OwnLibraryToHand(_) => (),
};

// A pending exact copy recipient and return receipt are reconstructed
// by resolving the original exile, including its replacement continuation.
const _: fn(&return_links::ExileContinuation) = |continuation| match continuation {
    return_links::ExileContinuation::Blink(_) => (),
    return_links::ExileContinuation::Copy {
        recipient,
        recipe: _,
        returning: _,
    } => match recipient {
        return_links::ExileCopyRecipient::ControlledSubtype(_)
        | return_links::ExileCopyRecipient::Source(_) => (),
    },
};

// Paid turn-up retains the chosen route, exact hidden recipe, and event
// continuation while a counter replacement decision is in flight.
check_record!(
    manifest::ManifestState,
    switch [],
    replay [
        permanents, spells, masked_copy_recipes, choices, payment, deaths,
        last_event, last_face_up, temporary_opposing_look, face_up_completion,
        graveyard_turn_up_sources
    ]
);
check_record!(
    manifest::FaceUpPaymentView,
    switch [],
    replay [object, controller, cost, x, x_symbols, method]
);
check_record!(
    manifest::FaceUpCompletion,
    switch [],
    replay [object, player, x, was_creature]
);
const _: fn(manifest::FaceUpMethod) = |method| match method {
    manifest::FaceUpMethod::ManifestMana
    | manifest::FaceUpMethod::CloakMana
    | manifest::FaceUpMethod::Disguise
    | manifest::FaceUpMethod::Morph
    | manifest::FaceUpMethod::Megamorph => (),
};

// Replaying the private hand pick and public answer recreates the exact
// immediate casting offer, including the forced finish on a correct guess.
check_record!(
    ResolutionFreeCasts,
    switch [],
    replay [
        hand_guess, discard_instead_of_mana, uncast_to_hand, siege_transformed,
        paid, spell_kinds, casts_remaining, pending_cast, remaining_mana_value,
        alternative_cost, maximum_mana_value, permanent_type, permanent_spell_only,
        origin, additional_origin, include_owned_viewable_exile, exile_on_graveyard,
        allow_lands, player, remaining
    ]
);
check_record!(ManaValueGuessView, switch [], replay [player, greater_than, chosen, guessed_greater]);

check_record!(search::LibrarySearchWindow, switch [], replay [owner, cards]);

check_record!(
    target_library::LibraryMovementHistory,
    switch [],
    replay [target, attackers]
);
check_record!(
    target_library::TargetLibraryChoice,
    switch [],
    replay [source, controller, choice, subject]
);

const _: fn(target_library::LibraryChoiceSubject) = |subject| match subject {
    target_library::LibraryChoiceSubject::Targets(_)
    | target_library::LibraryChoiceSubject::Attackers(_)
    | target_library::LibraryChoiceSubject::DepartedSource(_) => (),
};
check_record!(
    target_library::AttackerPlacement,
    switch [],
    replay [attackers, placed, remaining, ordered, pile]
);

check_record!(
    search::SearchChoice,
    switch [],
    replay [
        spec, defer_shuffle, entry_counters, minimum, different_names, include_graveyard, require_graveyard_matches,
        library_prohibited, distinct_colors, distinct_powers, paired_qualities, selected,
        distributed, partition_cohort, destination_pending
    ]
);

check_record!(
    OptionalSearchSequence,
    switch [],
    replay [players, next, land_controller_only, simultaneous, maximum, tapped, required_top]
);

check_record!(
    targeting::Announcement,
    switch [],
    replay [
        behold_required, maximum_timing_x, origin_alternative_cost, resolution_cast_x_symbols,
        resolution_madness_card,
        spectacle_cost, item, spec, plan, group,
        trigger, payment, cost, equip_zero_available, cycling_zero_mana_available, exhaust_reuse_authorized,
        activation_cost_route, total_cost, activation_discount, generic_cost_increase,
        activation_choice, activation_reductions, spell_order_costs, foretold_face,
        limited_cast_permission, zero_cast_provider, origin_counter_cost, origin_additional_cost,
        counter_payment,
        attempt_id, pay_window, production, mana_output, additional, additional_life, defiler_selection,
        additional_group_complete, additional_group, creature_counter_cost, forage, casualty,
        conspire, cast_costs, evidence, convoke, harmonizer, harmonize_discount, additional_paid
    ]
);

check_record!(
    OutsideGameState,
    switch [],
    replay [
        companions, mode, pools, choice, pending_entry, pool_versions, plays_remaining,
        next_choice_id, known
    ]
);

check_record!(
    outside_choices::Choice,
    switch [],
    replay [
        id, owner, first, pair, kind, self_origin, self_effects
    ]
);

check_record!(
    delayed_steps::DelayedStep,
    switch [],
    replay [steps, active_player, wait_for_next_turn, expires_turn, item]
);

// Pile assignments use public permanent references. Both random indices are
// consumed only after the final assignment on the current branch.
check_record!(SacrificePilesView, switch [], replay [controller, remaining, piles]);
check_record!(PreventionDamageShieldView, switch [], replay [
    id, source, recipient, mandatory_target, from_white_spell, cause_spell_colors
]);

check_record!(
    linked_choices::ChoiceState,
    switch [],
    replay [
        hand, hand_library_search, zone_search, library_cast, deployment, piles, sacrifice_piles, keep_types,
        sacrifice, links, ability_exile_links, card_names, entry_emblems, evidence_links, craft_links,
        free_cast_uses, free_cast_approvals, exile_zero_uses, graveyard_paid_permissions,
        ordinary_graveyard_plays,
        paid_exile_allowances, collected_exiles, linked_exile_mode, linked_exile_selected,
        legendary_search, delayed_steps, play_grants, play_approvals, library_entry_counter,
        null_cast_links, secret_creature_types, hidden, last_public_exile_marker
    ]
);

check_record!(
    PaidGraveyardCastPermission,
    switch [],
    replay [
        id, source, player, turn, entry_counter, additional_types, repeat_with_forage,
        instant_sorcery_any_graveyard, emblem_own_graveyard_instant_sorcery, spell_subtype,
        exact_card, play_tapped, ordinary_play,
        own_creature_target_surcharge
    ]
);

check_record!(
    search_game::SearchChance,
    switch [orders],
    replay [counts, opening, invalid]
);

check_record!(
    DamageSource,
    switch [],
    replay [exile_damaged_if_dies_this_turn, exile_damaged_creatures_only, facts, object, reference, controller, keywords]
);

check_record!(
    replacements::DamageHistory,
    switch [],
    replay [index, used, preventions]
);

check_record!(
    replacements::DamageRedirectionRecipients,
    switch [],
    replay [by_player, by_target, counter_prevention]
);

check_record!(
    replacements::CounterPreventionIndex,
    switch [],
    replay [positions, applied]
);

check_record!(
    replacements::DamageBatch,
    switch [],
    replay [paused, events, remembering, heals, damage_counters, replacement_counter_placements,
        damage_mills, prevention_triggers,
        prevented_for_tokens, prevented_for_damage, reflected_damage, optional_damage_recipient, whole_event_shields,
        used_preventions, chosen_player_redirection, redirect_recipients,
        order, next, used, cause_spell_colors]
);

check_record!(
    ControlledDamageDoublerView,
    switch [],
    replay [id, source, source_card, controller]
);

check_record!(
    CreatureDamageRedirectionView,
    switch [],
    replay [id, source, source_card, controller, recipient, player_and_permanents_this_turn, follow_source_attachment]
);

check_record!(
    mana_lots::ManaState,
    switch [],
    replay [pools, retained_colors_until_cleanup, inert_copy_sources, prepared, effect_quality,
        announcement_quality, trace, replay, choice, tap_bonus, tap_production]
);
check_record!(
    TapProductionChoice,
    switch [],
    replay [actor, source, receipt, production, quality, previous]
);
check_record!(
    TapProductionReplacement,
    switch [],
    replay [source, ability, kind]
);
check_record!(
    ManaTapReceipt,
    switch [],
    replay [primary_tap, base, production_effects, sources, choices]
);
check_record!(
    ManaTapBonus,
    switch [],
    replay [fixed, amount, colorless, land_at_tap, basic_land_types, artifact_token_at_tap, creature_at_tap, multiplier]
);

check_record!(
    DamageSourceChoiceView,
    switch [],
    replay [player, candidates, stack_objects, limit, required_color, all_recipients, through_end_of_turn, follow_up]
);

check_record!(
    ChosenSourceShieldView,
    switch [],
    replay [id, source, controller, chosen, permanent, turn, combat_token, limit, required_color, all_recipients, through_end_of_turn, follow_up]
);

check_record!(
    SourceDamageLimitView,
    switch [],
    replay [recipient, remaining]
);

check_record!(
    replacements::FrozenTokenSource,
    switch [],
    replay [player, effect, words, attached]
);

check_record!(
    replacements::TokenBatch,
    switch [],
    replay [first_this_turn, optional, offered, frozen, recipes, player, original_player, groups, effect, used, completion]
);

check_record!(
    PaidExileAllowance,
    switch [],
    replay [id, resolution, source, player, objects, expiry, remaining,
        life_instead_of_mana, free_creature, allow_all_card_types, cast_then_exile, spend_any_mana]
);

check_record!(
    event_objects::DepartureQuantities,
    switch [],
    replay [creature, owner, counters, mana_value, sacrificed, arrival, graveyard_companion, merged_arrivals]
);

check_record!(exert::AttackExert, switch [], replay [slots, next]);
check_record!(exert::AttackExertSlot, switch [], replay [source, line, trigger, due]);

// The completed targeting and program history reconstruct the optional exclusion.
check_record!(
    effect_choices::RepeatedLifeChoice,
    switch [],
    replay [payer, remaining, life, excluded_sacrifice]
);
